use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Default)]
pub struct Bindings(Mutex<Vec<(Shortcut, usize)>>);

pub fn dispatch(app: &AppHandle, key: &Shortcut, event: tauri_plugin_global_shortcut::ShortcutEvent) {
    if event.state != ShortcutState::Pressed { return; }
    let state = app.state::<Bindings>();
    let action = state.0.lock().unwrap().iter().find(|(k,_)| k == key).map(|(_,i)| *i);
    if let Some(index) = action {
        let _ = app.emit_to("main", "shortcut", index);
    }
}

fn parse(keys: &[String]) -> Result<Vec<Shortcut>, String> {
    if !keys.is_empty() && keys.len() != 5 { return Err("快捷键数量不正确".into()); }
    let mut result = Vec::new();
    for raw in keys {
        let key: Shortcut = raw.parse().map_err(|_| format!("无法识别快捷键 {raw}"))?;
        if key.mods.is_empty() { return Err("请使用组合键".into()); }
        if result.contains(&key) { return Err(format!("{raw} 重复，请更换快捷键")); }
        result.push(key);
    }
    Ok(result)
}

// Register changes on the UI thread. Keep working bindings until every new one succeeds.
#[tauri::command]
pub fn set_shortcuts(window: WebviewWindow, keys: Vec<String>, startup: bool) -> Result<Vec<String>, String> {
    if window.label() != "main" { return Err("请在主窗口设置快捷键".into()); }
    let next = parse(&keys)?;
    let state = window.state::<Bindings>();
    let mut old = state.0.lock().unwrap();
    let manager = window.global_shortcut();
    let mut added = Vec::new();
    let mut conflicts = Vec::new();
    let mut bindings = Vec::new();
    for (i, key) in next.iter().copied().enumerate() {
        if !old.iter().any(|(k,_)| *k == key) {
            if manager.register(key).is_err() {
                if !startup {
                    for k in added { let _ = manager.unregister(k); }
                    return Err(format!("{} 已被占用，请更换快捷键", keys[i]));
                }
                conflicts.push(keys[i].clone());
                continue;
            }
            added.push(key);
        }
        bindings.push((key, i));
    }
    for &(key, _) in old.iter() {
        if !next.contains(&key) { let _ = manager.unregister(key); }
    }
    *old = bindings;
    Ok(conflicts)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_bindings_before_replacing_them() {
        let mut keys = ["Alt+Space","Alt+Q","Alt+W","Alt+B","Alt+E"].map(String::from);
        assert!(parse(&keys).is_ok());
        keys[1] = "Alt+B".into();
        assert!(parse(&keys).is_err());
        keys[1] = "Q".into();
        assert!(parse(&keys).is_err());
        assert!(parse(&[]).unwrap().is_empty());
    }
}
