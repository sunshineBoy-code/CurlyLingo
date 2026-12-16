use crate::{config::CloseAction, set_memory_target};
use tauri::{
    menu::MenuBuilder,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    App, AppHandle, Emitter, Manager, WebviewWindow,
};

const ID: &str = "curlylingo";

fn restore(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("main") {
        if !window.is_visible()? {
            window.show()?;
            set_memory_target(&window, false);
        }
        if window.is_minimized()? { window.unminimize()?; }
        window.set_focus()?;
    }
    Ok(())
}

pub fn create(app: &App) -> tauri::Result<()> {
    let menu = MenuBuilder::new(app)
        .text("open", "打开译小卷")
        .text("close-settings", "关闭行为设置…")
        .separator()
        .text("quit", "退出程序")
        .build()?;
    TrayIconBuilder::with_id(ID)
        .icon(app.default_window_icon().expect("缺少应用图标").clone())
        .tooltip("译小卷 · CurlyLingo")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left, button_state: MouseButtonState::Up, ..
            } = event {
                let _ = restore(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => { let _ = restore(app); }
            "close-settings" => {
                let _ = restore(app).and_then(|_| app.emit_to("main", "close-settings", ()));
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

#[tauri::command]
pub async fn show_main(app: AppHandle) -> tauri::Result<()> {
    restore(&app)
}

#[tauri::command]
pub async fn close_main(window: WebviewWindow, action: CloseAction) -> Result<(), String> {
    if window.label() != "main" { return Err("请在主窗口操作".into()); }
    match action {
        CloseAction::Tray => {
            // Never hide the last way to recover the main window.
            if window.app_handle().tray_by_id(ID).is_none() {
                return Err("系统托盘不可用，请使用标题栏的最小化按钮或退出程序".into());
            }
            window.hide().map_err(|_| "无法最小化到系统托盘")?;
            set_memory_target(&window, true);
        }
        CloseAction::Exit => window.app_handle().exit(0),
    }
    Ok(())
}
