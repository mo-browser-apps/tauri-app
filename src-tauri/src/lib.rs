mod feedback;
mod menu;
mod navigation;
mod settings;
mod updates;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewWindowBuilder, WindowEvent};

/// The app's identity for Settings, About: `productName`, `version` and `bundle.copyright` in
/// tauri.conf.json.
#[derive(Serialize)]
struct AppInfo {
    name: String,
    version: String,
    copyright: String,
    /// "Apple Silicon", "Intel", "64-bit" or "ARM64"; empty when unknown.
    architecture: String,
}

#[tauri::command]
fn get_app_info(app: AppHandle) -> AppInfo {
    let architecture = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => "Apple Silicon",
        ("macos", "x86_64") => "Intel",
        (_, "aarch64") => "ARM64",
        (_, "x86_64") => "64-bit",
        _ => "",
    };
    AppInfo {
        name: app.package_info().name.clone(),
        version: app.package_info().version.to_string(),
        copyright: app.config().bundle.copyright.clone().unwrap_or_default(),
        architecture: architecture.into(),
    }
}

// Async: creating a window from a synchronous command can deadlock on Windows.
#[tauri::command]
async fn open_settings(app: AppHandle, section: String) -> tauri::Result<()> {
    settings::open(&app, &section)
}

// Async, as open_settings.
#[tauri::command]
async fn open_feedback(app: AppHandle) -> tauri::Result<()> {
    feedback::open(&app)
}

/// A command chosen from the application menu, run by the main window's renderer.
#[derive(Clone, Serialize, Deserialize)]
struct MenuCommand {
    command: String,
}

/// The renderer reports what it shows (`MenuState` in src/lib/ipc.ts) so the menu can enable its
/// commands. The template has none yet: read the state here when you add one.
#[tauri::command]
fn set_menu_state(_state: serde_json::Value) {}

/// Runs a command in the main window as if it were chosen from the menu, and brings it forward.
#[tauri::command]
fn dispatch_menu_command(app: AppHandle, command: MenuCommand) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("main") {
        window.unminimize()?;
        window.show()?;
        window.set_focus()?;
    }
    app.emit_to("main", "menu-command", command)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Links are opened by the navigation guard (navigation.rs), not by the plugin's script, so
        // the renderer needs no opener permission.
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let saved = settings::load(app.handle());
            // Before the window opens, so it never flashes the other theme.
            app.set_theme(settings::theme(&saved.theme));
            if updates::enabled(app.handle()) && saved.check_for_updates_automatically {
                updates::check_later(app.handle().clone());
            }
            app.manage(std::sync::Mutex::new(saved));
            // The main window is described in tauri.conf.json (`create: false`) and built here, so it
            // gets the navigation guard.
            let main = &app.config().app.windows[0];
            navigation::guard(app.handle(), WebviewWindowBuilder::from_config(app, main)?)
                .build()?;
            menu::install(app.handle())?;
            Ok(())
        })
        .on_menu_event(menu::handle)
        // One main window: closing it quits the app, Settings included.
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, WindowEvent::Destroyed) {
                window.app_handle().exit(0);
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            open_settings,
            open_feedback,
            settings::get_settings,
            settings::set_check_for_updates_automatically,
            settings::set_theme,
            updates::check_for_updates,
            feedback::send_feedback,
            set_menu_state,
            dispatch_menu_command,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
