use crate::AppState;
use semver::Version;
use serde::Deserialize;
use std::{sync::Mutex, time::Duration};
use tauri::{ipc::Channel, Manager, WebviewWindow};
use tauri_plugin_updater::{Update, UpdaterExt};

const RELEASE: &str = "https://api.github.com/repos/sunshineBoy-code/CurlyLingo/releases/latest";
const DOWNLOAD: &str = "https://github.com/sunshineBoy-code/CurlyLingo/releases/download";

#[derive(Default)]
pub struct Pending(Mutex<Option<Package>>);

struct Package {
    update: Update,
    bytes: Option<Vec<u8>>,
}

#[derive(Deserialize)]
struct Release { tag_name: String }

fn main_only(window: &WebviewWindow) -> Result<(), String> {
    if window.label() != "main" { return Err("请在主窗口操作更新".into()); }
    Ok(())
}

fn newer(tag: &str, current: &Version) -> Result<Option<Version>, String> {
    let version = Version::parse(tag.strip_prefix('v').unwrap_or(tag))
        .map_err(|_| "无法识别发布版本号")?;
    Ok((version.pre.is_empty() && version.cmp_precedence(current).is_gt()).then_some(version))
}

fn valid_asset(version: &Version, tag: &str, url: &str) -> bool {
    url == format!("{DOWNLOAD}/{tag}/CurlyLingo_{version}_x64-setup.exe")
}

#[tauri::command]
pub async fn check_update(window: WebviewWindow) -> Result<Option<String>, String> {
    main_only(&window)?;
    let pending = window.state::<Pending>();
    *pending.0.lock().unwrap() = None;
    // The initial release predates latest.json. Check the GitHub release first so it still works.
    let release = window.state::<AppState>().http.get(RELEASE)
        .header("User-Agent", "CurlyLingo")
        .timeout(Duration::from_secs(15))
        .send().await.and_then(|response| response.error_for_status())
        .map_err(|_| "暂时无法检查更新，请检查 GitHub 连接后重试")?
        .json::<Release>().await.map_err(|_| "无法读取 GitHub 发布信息")?;
    let Some(version) = newer(&release.tag_name, &window.package_info().version)? else {
        return Ok(None);
    };
    let updater = window.updater_builder()
        .timeout(Duration::from_secs(20))
        .configure_client(|client| client.https_only(true))
        .build().map_err(|_| "更新配置错误")?;
    let mut update = updater.check().await.map_err(|_| "无法获取签名更新清单，请稍后重试")?
        .ok_or("更新清单尚未同步，请稍后重试")?;
    if update.version != version.to_string() || !valid_asset(&version, &release.tag_name, update.download_url.as_str()) {
        return Err("更新清单与发布版本不匹配，已停止更新".into());
    }
    update.timeout = Some(Duration::from_secs(120));
    *pending.0.lock().unwrap() = Some(Package { update, bytes: None });
    Ok(Some(version.to_string()))
}

#[tauri::command]
pub async fn download_update(window: WebviewWindow, on_progress: Channel<u64>) -> Result<(), String> {
    main_only(&window)?;
    let pending = window.state::<Pending>();
    let mut package = pending.0.lock().unwrap().take().ok_or("请先检查更新")?;
    let mut received = 0;
    let mut previous = 0;
    let bytes = package.update.download(|chunk, total| {
        received += chunk as u64;
        if let Some(total) = total.filter(|n| *n > 0) {
            let percent = (received * 100 / total).min(100);
            if percent != previous {
                previous = percent;
                let _ = on_progress.send(percent);
            }
        }
    }, || {}).await.map_err(|err| match err {
        tauri_plugin_updater::Error::Network(_) | tauri_plugin_updater::Error::Reqwest(_) =>
            "下载更新失败，请检查网络后重试",
        _ => "安装包签名或版本校验未通过，已停止更新",
    })?;
    package.bytes = Some(bytes);
    *pending.0.lock().unwrap() = Some(package);
    Ok(())
}

#[tauri::command]
pub async fn install_update(window: WebviewWindow) -> Result<(), String> {
    main_only(&window)?;
    if window.state::<AppState>().cancel.lock().unwrap().is_some() {
        return Err("请等待翻译完成".into());
    }
    let package = window.state::<Pending>().0.lock().unwrap().take().ok_or("请先检查更新")?;
    let bytes = package.bytes.ok_or("请先下载更新")?;
    // Tauri verifies the signed version and bytes again before handing off to NSIS.
    package.update.install(bytes).map_err(|_| "无法验证或启动安装包，请重新检查更新".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_newer_stable_versions_are_offered() {
        let current = Version::new(1, 0, 0);
        for tag in ["1.0.0", "v1.0.0", "0.9.9", "1.0.0+2", "1.1.0-beta.1"] {
            assert_eq!(newer(tag, &current).unwrap(), None);
        }
        assert_eq!(newer("v1.0.10", &current).unwrap(), Some(Version::new(1, 0, 10)));
        assert!(newer("latest", &current).is_err());
    }
    #[test]
    fn update_is_pinned_to_the_release_and_installer() {
        let version = Version::new(1, 2, 0);
        let url = format!("{DOWNLOAD}/1.2.0/CurlyLingo_1.2.0_x64-setup.exe");
        assert!(valid_asset(&version, "1.2.0", &url));
        for other in [url.replace("github.com", "example.org"), url.replace("https:", "http:"),
                      url.replace("/1.2.0/", "/1.0.0/"), url.replace("x64", "x86")] {
            assert!(!valid_asset(&version, "1.2.0", &other));
        }
    }
}
