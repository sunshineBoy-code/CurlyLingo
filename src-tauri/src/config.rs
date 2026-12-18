use crate::vault;
use serde::{Deserialize, Serialize};
use std::{fs, io::ErrorKind, path::PathBuf, sync::{LazyLock, Mutex}, time::{SystemTime, UNIX_EPOCH}};
use tauri::{AppHandle, Manager};

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    name: String,
    pub base_url: String,
    pub model: String,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CloseAction { Tray, Exit }

#[derive(Clone, Default, Deserialize, Serialize)]
pub struct Settings {
    profiles: Vec<Profile>,
    active: String,
    pub context: String,
    pub terms: Vec<[String; 2]>,
    #[serde(rename = "closeAction", skip_serializing_if = "Option::is_none")]
    close_action: Option<CloseAction>,
}

fn path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_config_dir().map(|p| p.join("settings.json"))
        .map_err(|_| "无法定位用户配置目录".into())
}

static SETTINGS_CACHE: LazyLock<Mutex<Option<Settings>>> = LazyLock::new(Default::default);

#[tauri::command]
pub fn settings(app: AppHandle) -> Result<Settings, String> {
    if let Some(cached) = SETTINGS_CACHE.lock().unwrap().as_ref() {
        return Ok(cached.clone());
    }
    let loaded = match fs::read(path(&app)?) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| "配置文件损坏，请检查 settings.json".to_string()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Settings::default()),
        Err(_) => Err("无法读取配置文件".to_string()),
    }?;
    *SETTINGS_CACHE.lock().unwrap() = Some(loaded.clone());
    Ok(loaded)
}

impl Settings {
    fn save(&self, app: &AppHandle) -> Result<(), String> {
        let file = path(app)?;
        let tmp = file.with_extension("tmp");
        let data = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        fs::create_dir_all(file.parent().unwrap())
            .and_then(|_| fs::write(&tmp, data))
            .and_then(|_| fs::rename(tmp, file))
            .map_err(|_| "配置保存失败，请检查目录写入权限".to_string())?;
        *SETTINGS_CACHE.lock().unwrap() = Some(self.clone());
        Ok(())
    }

    pub fn selected(&self, id: &str) -> Result<&Profile, String> {
        if id.is_empty() { return self.current(); }
        self.profiles.iter().find(|p| p.id == id).ok_or_else(|| "指定接口已删除，请在翻译偏好中重新选择".into())
    }

    pub fn current(&self) -> Result<&Profile, String> {
        self.profiles.iter().find(|p| p.id == self.active).ok_or_else(|| "请先配置 API 接口".into())
    }
}

impl Profile {
    pub fn validate_endpoint(&mut self) -> Result<(), String> {
        self.base_url = self.base_url.trim().trim_end_matches('/').into();
        let url = reqwest::Url::parse(&self.base_url).map_err(|_| "请填写完整的 Base URL")?;
        let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
        if !(url.scheme() == "https" || (local && url.scheme() == "http"))
            || url.host_str().is_none() || !url.username().is_empty() || url.password().is_some()
            || url.query().is_some() || url.fragment().is_some() {
            return Err("请使用 HTTPS 地址，不含账号、查询参数或片段".into());
        }
        if self.base_url.ends_with("/chat/completions") {
            return Err("Base URL 请去掉末尾的 /chat/completions".into());
        }
        Ok(())
    }

    pub fn validate(&mut self) -> Result<(), String> {
        self.validate_endpoint()?;
        self.model = self.model.trim().into();
        self.name = self.name.trim().into();
        if self.model.is_empty() {
            return Err("请填写模型名称".into());
        }
        if self.name.is_empty() { self.name.clone_from(&self.model); }
        Ok(())
    }

    pub fn key(&self, input: &str) -> Result<String, String> {
        let key = input.trim();
        if !key.is_empty() { return Ok(key.into()); }
        vault::read(&self.id, &self.base_url)?.ok_or_else(|| "请填写 API Key，地址变更后需重新输入".into())
    }
}

#[tauri::command]
pub fn save_close_action(app: AppHandle, action: Option<CloseAction>) -> Result<Settings, String> {
    let mut cfg = settings(app.clone())?;
    cfg.close_action = action;
    cfg.save(&app)?;
    Ok(cfg)
}

#[tauri::command]
pub fn save_profile(app: AppHandle, mut profile: Profile, key: String) -> Result<Settings, String> {
    let mut cfg = settings(app.clone())?;
    profile.validate()?;
    let previous = if profile.id.is_empty() {
        profile.id = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos().to_string();
        None
    } else {
        Some(cfg.profiles.iter().position(|p| p.id == profile.id).ok_or("接口不存在")?)
    };
    let secret = profile.key(&key)?;
    if !key.trim().is_empty() {
        vault::write(&profile.id, &profile.base_url, &secret)?;
    }
    cfg.active.clone_from(&profile.id);
    let old = if let Some(index) = previous {
        Some(std::mem::replace(&mut cfg.profiles[index], profile))
    } else {
        cfg.profiles.push(profile);
        None
    };
    cfg.save(&app)?;
    if let Some(old) = old {
        if old.base_url != cfg.current()?.base_url { vault::remove(&old.id, &old.base_url)?; }
    }
    Ok(cfg)
}

#[tauri::command]
pub fn select_profile(app: AppHandle, id: String) -> Result<Settings, String> {
    let mut cfg = settings(app.clone())?;
    cfg.active = id;
    cfg.current()?;
    cfg.save(&app)?;
    Ok(cfg)
}

#[tauri::command]
pub fn delete_profile(app: AppHandle, id: String) -> Result<Settings, String> {
    let mut cfg = settings(app.clone())?;
    let i = cfg.profiles.iter().position(|p| p.id == id).ok_or("接口不存在")?;
    let old = cfg.profiles.remove(i);
    if cfg.active == id {
        cfg.active = cfg.profiles.first().map(|p| p.id.clone()).unwrap_or_default();
    }
    cfg.save(&app)?;
    vault::remove(&old.id, &old.base_url)?;
    Ok(cfg)
}

#[tauri::command]
pub fn save_project(app: AppHandle, context: String, terms: Vec<[String; 2]>) -> Result<Settings, String> {
    let mut cfg = settings(app.clone())?;
    cfg.context = context.trim().into();
    cfg.terms = terms;
    cfg.save(&app)?;
    Ok(cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_preference_is_optional_and_preserves_existing_settings() {
        let original = serde_json::json!({
            "profiles": [], "active": "", "context": "Project", "terms": [["工作区", "workspace"]]
        });
        let mut settings: Settings = serde_json::from_value(original.clone()).unwrap();
        assert!(settings.close_action.is_none());
        settings.close_action = Some(CloseAction::Tray);
        let saved = serde_json::to_value(settings).unwrap();
        assert_eq!(saved["closeAction"], "tray");
        let mut reloaded: Settings = serde_json::from_value(saved).unwrap();
        reloaded.close_action = None;
        assert_eq!(serde_json::to_value(reloaded).unwrap(), original);
    }
}
