use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const MINI: &str = "mini";
pub const MAIN: &str = "main";

/// Focus the main window, creating nothing: the window always exists.
pub fn focus_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Open (or focus) the always-on-top mini player window.
pub fn open_mini(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(MINI) {
        window.show()?;
        window.unminimize()?;
        window.set_focus()?;
        return Ok(());
    }

    WebviewWindowBuilder::new(app, MINI, WebviewUrl::App("index.html".into()))
        .title("GimFerro Mini")
        .inner_size(400.0, 300.0)
        .min_inner_size(320.0, 220.0)
        .always_on_top(true)
        .resizable(true)
        .center()
        .build()?;
    Ok(())
}
