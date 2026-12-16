use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

#[tauri::command]
pub async fn set_capsule(app: AppHandle, enabled: bool) -> tauri::Result<()> {
    if let Some(ball) = app.get_webview_window("capsule") {
        if !enabled { ball.destroy()?; }
    } else if enabled {
        // Build off the UI thread on Windows. The page shows itself only after its listeners are ready.
        WebviewWindowBuilder::new(&app, "capsule", WebviewUrl::App("index.html".into()))
            .title("译小卷悬浮球")
            .inner_size(64., 64.)
            .resizable(false)
            .visible(false)
            .focused(false)
            .transparent(true)
            .shadow(false)
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .build()?;
    }
    Ok(())
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape { Ball, Pill, Card, Menu, Edge }

// Anchor to the nearest horizontal screen edge and keep the whole window inside the work area.
fn anchor(pos: i32, old: i32, new: i32, origin: i32, extent: i32) -> i32 {
    let x = if pos - origin + old / 2 > extent / 2 { pos + old - new } else { pos };
    x.clamp(origin, origin + (extent - new).max(0))
}

#[tauri::command]
pub async fn layout_capsule(window: WebviewWindow, shape: Shape, size: u32) -> tauri::Result<()> {
    if window.label() != "capsule" { return Ok(()); }
    let first = !window.is_visible()?;
    let reference = if first { window.get_webview_window("main") } else { None };
    let monitor = reference.as_ref().unwrap_or(&window).current_monitor()?.or(window.primary_monitor()?);
    let Some(monitor) = monitor else { return window.show() };
    let area = monitor.work_area();
    let scale = monitor.scale_factor();
    let px = |value: f64| (value * scale).round() as i32;
    let diameter = size.clamp(40, 88) as f64 + 8.;
    let (w, h) = match shape {
        Shape::Ball => (diameter, diameter),
        Shape::Menu => (diameter + 176., 160.),
        Shape::Edge => (22., diameter),
        Shape::Pill => (284., 82.),
        Shape::Card => (344., 174.),
    };
    let (width, height) = (px(w), px(h));
    let (left, top) = (area.position.x, area.position.y);
    let (screen_w, screen_h) = (area.size.width as i32, area.size.height as i32);
    let old = window.inner_size()?;
    let pos = window.outer_position()?;
    let (x, y) = if matches!(shape, Shape::Edge) {
        let x = if pos.x - left + old.width as i32 / 2 < screen_w / 2 { left } else { left + screen_w - width };
        (x, (pos.y + (old.height as i32 - height)/2).clamp(top, top + (screen_h-height).max(0)))
    } else if first {
        (left + screen_w - width - px(24.), top + (screen_h - height) / 2)
    } else {
        (anchor(pos.x, old.width as i32, width, left, screen_w),
         (pos.y + (old.height as i32 - height) / 2).clamp(top, top + (screen_h - height).max(0)))
    };
    window.set_position(PhysicalPosition::new(x, y))?;
    window.set_size(PhysicalSize::new(width as u32, height as u32))?;
    if first { window.show()?; }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expands_inwards_on_either_side_and_handles_negative_origins() {
        assert_eq!(anchor(1850, 64, 344, 0, 1920), 1570);
        assert_eq!(anchor(1570, 344, 64, 0, 1920), 1850);
        assert_eq!(anchor(-1900, 64, 344, -1920, 1920), -1900);
        assert_eq!(anchor(-20, 64, 344, -1920, 1920), -344);
    }
}
