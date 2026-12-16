#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod client;
mod capsule;
mod config;
mod format;
mod translation;
mod tray;
mod updates;
mod vault;

use std::sync::{atomic::{AtomicBool, Ordering}, Mutex};
use tauri::{Emitter, Manager};
use tokio::sync::oneshot;
use translation::{Request, Output};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
};
use windows_core::Interface;

struct AppState {
    http: reqwest::Client,
    cancel: Mutex<Option<oneshot::Sender<()>>>,
}

fn set_memory_target(view: &tauri::WebviewWindow, minimized: bool) {
    let level = if minimized {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
    } else {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
    };
    // with_webview runs on the owning thread. Older WebView2 runtimes lack this optional API.
    if let Err(error) = view.with_webview(move |webview| unsafe {
        let Ok(core) = webview.controller().CoreWebView2() else { return };
        let Ok(core) = core.cast::<ICoreWebView2_19>() else { return };
        if let Err(error) = core.SetMemoryUsageTargetLevel(level) {
            eprintln!("WebView2 内存模式切换失败: {error}");
        }
    }) {
        eprintln!("无法更新 WebView2 内存模式: {error}");
    }
}

#[tauri::command]
fn cancel(state: tauri::State<'_, AppState>) {
    if let Some(tx) = state.cancel.lock().unwrap().take() {
        let _ = tx.send(());
    }
}

#[tauri::command]
async fn translate(req: Request, app: tauri::AppHandle, state: tauri::State<'_, AppState>,
    on_stage: tauri::ipc::Channel<&'static str>) -> Result<Output, String> {
    let cfg = config::settings(app)?;
    let (tx, rx) = oneshot::channel();
    {
        let mut active = state.cancel.lock().unwrap();
        if active.is_some() { return Err("已有翻译正在进行".into()); }
        *active = Some(tx);
    }
    let result = tokio::select! {
        _ = rx => return Err("已取消翻译".into()),
        reply = translation::run(req, cfg, &state.http, on_stage) => reply,
    };
    state.cancel.lock().unwrap().take();
    result
}

fn main() {
    // One active translation at a time. Keep a second worker available for cancellation and IPC.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("无法启动异步运行时");
    tauri::async_runtime::set(runtime.handle().clone());
    let minimized = AtomicBool::new(false);
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updates::Pending::default())
        .setup(|app| {
            if let Err(error) = tray::create(app) {
                eprintln!("无法创建系统托盘图标: {error}");
            }
            Ok(())
        })
        .on_window_event(move |window, event| {
            if let tauri::WindowEvent::Destroyed = event {
                if window.label() == "main" {
                    window.app_handle().exit(0);
                } else if window.label() == "capsule" {
                    let _ = window.emit_to("main", "capsule-closed", ());
                }
                return;
            }
            if window.label() != "main" { return; }
            if let tauri::WindowEvent::Resized(_) = event {
                let Ok(next) = window.is_minimized() else { return };
                if minimized.swap(next, Ordering::Relaxed) != next {
                    if let Some(view) = window.get_webview_window("main") {
                        set_memory_target(&view, next);
                    }
                }
            }
        })
        .manage(AppState { http: client::http(), cancel: Mutex::new(None) })
        .invoke_handler(tauri::generate_handler![
            translate, cancel, translation::analyze, client::test_profile, client::list_models,
            capsule::set_capsule, capsule::layout_capsule,
            tray::show_main, tray::close_main, config::save_close_action,
            updates::check_update, updates::download_update, updates::install_update,
            config::settings, config::save_profile, config::delete_profile,
            config::select_profile, config::save_project
        ])
        .run(tauri::generate_context!())
        .expect("无法启动译小卷 · CurlyLingo");
}
