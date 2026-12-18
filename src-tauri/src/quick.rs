use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows::Win32::{
    Foundation::{HGLOBAL, HWND, LPARAM, WPARAM},
    System::{Com::*, DataExchange::*, Memory::*},
    UI::{Accessibility::*, WindowsAndMessaging::*},
};

const LIMIT: usize = 32000;
const NO_SELECTION: &str = "未获取到选中文本。请先选中文字，或复制后使用「翻译剪贴板」。";

#[derive(Default)]
pub struct Current(Mutex<Option<Source>>);
#[derive(Clone, serde::Serialize)]
pub struct Source {
    text: String,
    error: String,
    menu: bool,
}

pub fn clear(app: &AppHandle) {
    app.state::<Current>().0.lock().unwrap().take();
    app.state::<crate::AppState>().cancel_for("quick");
}

// Some classic Edit controls do not expose a UIA TextPattern.
fn focused_edit() -> Option<HWND> {
    unsafe {
        let mut info = GUITHREADINFO { cbSize: std::mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        GetGUIThreadInfo(0, &mut info).ok()?;
        let mut name = [0u16; 128];
        let len = GetClassNameW(info.hwndFocus, &mut name);
        let class = String::from_utf16_lossy(&name[..len as usize]).to_ascii_lowercase();
        (class == "edit" || class.starts_with("windowsforms10.edit.")).then_some(info.hwndFocus)
    }
}

unsafe fn edit_message(hwnd: HWND, msg: u32, w: usize, l: isize) -> Result<usize, &'static str> {
    let mut value = 0;
    let ok = SendMessageTimeoutW(hwnd, msg, WPARAM(w), LPARAM(l), SMTO_ABORTIFHUNG, 400, Some(&mut value));
    if ok.0 == 0 { return Err(NO_SELECTION); }
    Ok(value)
}

fn edit_text(hwnd: HWND) -> Result<String, &'static str> {
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_STYLE);
        if style & ES_PASSWORD != 0 || edit_message(hwnd, 0x00d2, 0, 0)? != 0 { return Err(NO_SELECTION); }
        let mut start = 0u32;
        let mut end = 0u32;
        // EM_GETSEL, with full 32-bit offsets even for multiline documents.
        edit_message(hwnd, 0x00b0, &mut start as *mut _ as usize, &mut end as *mut _ as isize)?;
        if start >= end || end > 2_000_000 { return Err(NO_SELECTION); }
        if (end-start) as usize > LIMIT { return Err("选区过长，请分段翻译"); }
        let mut buf = vec![0u16; end as usize + 1];
        let n = edit_message(hwnd, WM_GETTEXT, buf.len(), buf.as_mut_ptr() as isize)?;
        if n < end as usize { return Err(NO_SELECTION); }
        Ok(String::from_utf16_lossy(&buf[start as usize..end as usize]))
    }
}

fn selection() -> Result<String, &'static str> {
    // Called only on a blocking worker. Release all UI Automation interfaces before COM.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().map_err(|_| NO_SELECTION)?;
        let read = || -> windows::core::Result<String> {
            let api: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
            let el = api.GetFocusedElement()?;
            if el.CurrentIsPassword()?.as_bool() { return Ok(Default::default()); }
            let pattern: IUIAutomationTextPattern = el.GetCurrentPatternAs(UIA_TextPatternId)?;
            let ranges = pattern.GetSelection()?;
            if ranges.Length()? != 1 { return Ok(Default::default()); }
            let range = ranges.GetElement(0)?;
            let text = range.GetText(LIMIT as i32 + 1)?.to_string();
            Ok(text)
        };
        let result = read();
        CoUninitialize();
        result.map_err(|_| NO_SELECTION)
    }
}

fn clipboard_text() -> Result<String, &'static str> {
    let empty = "剪贴板中没有可翻译的文本";
    unsafe {
        OpenClipboard(None).map_err(|_| "剪贴板正忙，请重试")?;
        let result = (|| {
            let mem = HGLOBAL(GetClipboardData(13).map_err(|_| empty)?.0);
            let len = (GlobalSize(mem) / 2).min(LIMIT + 1);
            let p = GlobalLock(mem) as *const u16;
            if p.is_null() { return Err(empty); }
            let data = std::slice::from_raw_parts(p, len);
            let end = data.iter().position(|&v| v == 0).unwrap_or(len);
            let text = String::from_utf16_lossy(&data[..end]);
            let _ = GlobalUnlock(mem);
            Ok(text)
        })();
        let _ = CloseClipboard();
        result
    }
}

fn capture(menu: bool) -> Source {
    let hwnd = unsafe { GetForegroundWindow() };
    let mut src = Source { text: String::new(), error: String::new(), menu };
    let result = if menu {
        focused_edit().map_or_else(selection, edit_text)
    } else {
        clipboard_text()
    };
    match result {
        Err(error) => src.error = error.into(),
        Ok(text) if text.encode_utf16().count() > LIMIT => src.error = "文本超过 32000 字，请分段处理".into(),
        Ok(text) if text.trim().is_empty() => src.error = if menu { NO_SELECTION } else { "剪贴板中没有可翻译的文本" }.into(),
        Ok(_) if menu && unsafe { GetForegroundWindow() } != hwnd => src.error = "窗口已切换，请重新选择".into(),
        Ok(text) => src.text = text,
    }
    src
}

#[tauri::command]
pub async fn open_quick(window: WebviewWindow, menu: bool) -> Result<(), String> {
    if window.label() != "main" { return Err("请从主窗口发起翻译".into()); }
    if let Some(view) = window.get_webview_window("quick") {
        if window.state::<crate::AppState>().is_busy("quick") {
            return view.set_focus().map_err(|e| e.to_string());
        }
    }
    let pos = window.cursor_position().map_err(|e| e.to_string())?;
    let src = tauri::async_runtime::spawn_blocking(move || capture(menu)).await.map_err(|e| e.to_string())?;
    let app = window.app_handle();
    *app.state::<Current>().0.lock().unwrap() = Some(src);
    let show = || -> tauri::Result<()> {
        let existing = app.get_webview_window("quick");
        let reuse = existing.is_some();
        let popup = match existing {
            Some(view) => view,
            None => WebviewWindowBuilder::new(app,"quick",WebviewUrl::App("index.html".into()))
                .title("译小卷快捷工具").visible(false).focused(false).decorations(false)
                .resizable(false).always_on_top(true).skip_taskbar(true).transparent(true)
                .shadow(false).inner_size(470.,260.).build()?,
        };
        if let Some(m) = window.monitor_from_point(pos.x, pos.y)? {
            let area = m.work_area();
            let scale = m.scale_factor();
            let w = (((if menu { 734. } else { 470. }) * scale) as i32).min(area.size.width as i32);
            let h = (((if menu { 390. } else { 260. }) * scale) as i32).min(area.size.height as i32);
            let left = area.position.x;
            let top = area.position.y;
            let x = (pos.x as i32 - w / 3).clamp(left, left + (area.size.width as i32 - w).max(0));
            let mut y = pos.y as i32 + (16. * scale) as i32;
            if y + h > top + area.size.height as i32 { y = pos.y as i32 - h - (16. * scale) as i32; }
            popup.set_position(PhysicalPosition::new(x,y.max(top)))?;
            popup.set_size(PhysicalSize::new(w as u32,h as u32))?;
        }
        if reuse { popup.emit_to("quick","quick-refresh",())?; }
        popup.show()?;
        popup.set_focus()
    };
    show().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn quick_data(window: WebviewWindow) -> Option<Source> {
    if window.label() != "quick" { return None; }
    window.state::<Current>().0.lock().unwrap().clone()
}
