#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod client;
mod capsule;
mod config;
mod format;
mod translation;
mod tray;
mod shortcuts;
mod quick;
mod updates;
mod vault;

use std::{collections::HashMap, sync::{atomic::{AtomicBool, Ordering}, Mutex}};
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
    tasks: Mutex<HashMap<String, oneshot::Sender<()>>>,
}

impl AppState {
    fn is_busy(&self, owner: &str) -> bool {
        self.tasks.lock().unwrap().contains_key(owner)
    }

    fn any_busy(&self) -> bool {
        !self.tasks.lock().unwrap().is_empty()
    }

    fn cancel_for(&self, owner: &str) {
        if let Some(tx) = self.tasks.lock().unwrap().remove(owner) {
            let _ = tx.send(());
        }
    }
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
fn cancel(window: tauri::WebviewWindow, state: tauri::State<'_, AppState>) {
    state.cancel_for(window.label());
}

#[tauri::command]
async fn translate(window: tauri::WebviewWindow, req: Request, options: client::Options, app: tauri::AppHandle, state: tauri::State<'_, AppState>,
    on_stage: tauri::ipc::Channel<&'static str>, stream: bool, on_delta: client::Delta) -> Result<Output, String> {
    let cfg = config::settings(app)?;
    run_task(window.label(), &state, translation::run(req, options, cfg, &state.http, on_stage, stream.then_some(on_delta))).await
}

#[tauri::command]
async fn generate(window: tauri::WebviewWindow, prompt: String, input: String, options: client::Options, stream: bool, on_delta: client::Delta,
    app: tauri::AppHandle, state: tauri::State<'_, AppState>) -> Result<String, String> {
    if !matches!(window.label(), "main" | "quick") || input.trim().is_empty() { return Err("请在主窗口输入内容".into()); }
    let cfg = config::settings(app)?;
    let profile = cfg.selected(&options.profile)?;
    let key = profile.key("")?;
    run_task(window.label(), &state, client::complete(&state.http, profile, &key, &prompt, &input, stream.then_some(on_delta), options.thinking_for(profile))).await
}

async fn run_task<T>(owner: &str, state: &AppState,
    work: impl std::future::Future<Output = Result<T, String>>) -> Result<T, String> {
    let (tx, rx) = oneshot::channel();
    {
        let mut active = state.tasks.lock().unwrap();
        if active.contains_key(owner) { return Err("已有任务正在进行".into()); }
        active.insert(owner.into(), tx);
    }
    let result = tokio::select! {
        _ = rx => Err("已取消翻译".into()),
        reply = work => reply,
    };
    state.tasks.lock().unwrap().remove(owner);
    result
}

fn main() {
    // Allow independent concurrent tasks per window (e.g. main and quick) plus cancellation and IPC.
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
        .manage(shortcuts::Bindings::default())
        .manage(quick::Current::default())
        .plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(shortcuts::dispatch).build())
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
                } else if window.label() == "quick" {
                    quick::clear(window.app_handle());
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
        .manage(AppState { http: client::http(), tasks: Mutex::new(HashMap::new()) })
        .invoke_handler(tauri::generate_handler![
            translate, generate, cancel, translation::analyze, translation::match_preview, client::test_profile, client::list_models,
            translation::clear_cache, shortcuts::set_shortcuts, quick::open_quick, quick::quick_data,
            capsule::set_capsule, capsule::layout_capsule,
            tray::show_main, tray::close_main, config::save_close_action,
            updates::check_update, updates::download_update, updates::install_update,
            config::settings, config::save_profile, config::delete_profile,
            config::select_profile, config::save_project
        ])
        .run(tauri::generate_context!())
        .expect("无法启动译小卷 · CurlyLingo");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use tokio::sync::Notify;

    #[tokio::test]
    async fn main_and_quick_tasks_run_independently() {
        let state = Arc::new(AppState { http: client::http(), tasks: Mutex::new(HashMap::new()) });
        let main_started = Arc::new(Notify::new());
        let main_release = Arc::new(Notify::new());

        let s1 = state.clone();
        let started = main_started.clone();
        let release = main_release.clone();
        let main_handle = tokio::spawn(async move {
            run_task("main", &s1, async move {
                started.notify_one();
                release.notified().await;
                Ok::<_, String>("main-done")
            }).await
        });

        main_started.notified().await;
        assert!(state.is_busy("main"));
        assert!(!state.is_busy("quick"));

        // Duplicate task on the same window is rejected.
        let dup = run_task("main", &state, async { Ok::<_, String>("dup") }).await;
        assert!(dup.is_err());

        // Quick window can run concurrently while main is busy.
        let quick_res = run_task("quick", &state, async { Ok::<_, String>("quick-done") }).await;
        assert_eq!(quick_res.unwrap(), "quick-done");
        assert!(state.is_busy("main"));

        // Cancelling quick does not cancel main.
        state.cancel_for("quick");
        assert!(state.is_busy("main"));

        main_release.notify_one();
        assert_eq!(main_handle.await.unwrap().unwrap(), "main-done");
        assert!(!state.is_busy("main"));
    }
}
