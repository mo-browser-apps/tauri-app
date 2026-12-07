//! The Settings window and the app-level settings it edits, kept in `settings.json` in the app's
//! config folder. The renderer draws the window at `#/settings/<section>` (src/components/settings).

use std::{fs, path::PathBuf, sync::Mutex};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State, Theme, WebviewUrl, WebviewWindowBuilder};

use crate::{feedback, navigation, updates};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// "system", "light" or "dark".
    pub theme: String,
    pub check_for_updates_automatically: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            check_for_updates_automatically: true,
        }
    }
}

/// What the renderer gets: the settings, and whether updates and feedback are configured. Without
/// them Settings hides their controls.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsReply {
    #[serde(flatten)]
    settings: Settings,
    updates_enabled: bool,
    feedback_enabled: bool,
}

fn file(app: &AppHandle) -> tauri::Result<PathBuf> {
    Ok(app.path().app_config_dir()?.join("settings.json"))
}

/// The saved settings; the defaults when there are none or the file can't be read.
pub fn load(app: &AppHandle) -> Settings {
    file(app)
        .ok()
        .and_then(|path| fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn save(app: &AppHandle, settings: &Settings) -> Result<SettingsReply, String> {
    let path = file(app).map_err(|error| error.to_string())?;
    let json = serde_json::to_vec_pretty(settings).map_err(|error| error.to_string())?;
    fs::create_dir_all(path.parent().expect("a file in a folder"))
        .and_then(|()| fs::write(&path, json))
        .map_err(|error| format!("Couldn't save {}: {error}", path.display()))?;
    Ok(reply(app, settings))
}

fn reply(app: &AppHandle, settings: &Settings) -> SettingsReply {
    SettingsReply {
        settings: settings.clone(),
        updates_enabled: updates::enabled(app),
        feedback_enabled: feedback::enabled(),
    }
}

/// The native theme for a setting; `None` follows the system.
pub fn theme(name: &str) -> Option<Theme> {
    match name {
        "light" => Some(Theme::Light),
        "dark" => Some(Theme::Dark),
        _ => None,
    }
}

#[tauri::command]
pub fn get_settings(app: AppHandle, state: State<Mutex<Settings>>) -> SettingsReply {
    reply(&app, &state.lock().unwrap())
}

#[tauri::command]
pub fn set_check_for_updates_automatically(
    app: AppHandle,
    state: State<Mutex<Settings>>,
    enabled: bool,
) -> Result<SettingsReply, String> {
    let mut settings = state.lock().unwrap();
    settings.check_for_updates_automatically = enabled;
    save(&app, &settings)
}

/// Applies the theme to every window at once; pages see it as `prefers-color-scheme`.
#[tauri::command]
pub fn set_theme(
    app: AppHandle,
    state: State<Mutex<Settings>>,
    theme: String,
) -> Result<SettingsReply, String> {
    let mut settings = state.lock().unwrap();
    settings.theme = if self::theme(&theme).is_some() {
        theme
    } else {
        "system".into()
    };
    app.set_theme(self::theme(&settings.theme));
    save(&app, &settings)
}

/// Opens the Settings window on `section` ("general" or "about"), or brings the open one forward
/// and switches it there. Call it off the main thread: building a window there can deadlock on
/// Windows.
pub fn open(app: &AppHandle, section: &str) -> tauri::Result<()> {
    let section = if section == "about" {
        "about"
    } else {
        "general"
    };
    if let Some(window) = app.get_webview_window("settings") {
        window.eval(format!("location.hash = '#/settings/{section}'"))?;
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    let url = WebviewUrl::App(format!("index.html#/settings/{section}").into());
    let builder = WebviewWindowBuilder::new(app, "settings", url)
        .title("Settings")
        .inner_size(560.0, 600.0)
        .min_inner_size(520.0, 400.0)
        .center();
    // As the main window in tauri.conf.json: the traffic lights on the 48px toolbar's baseline.
    #[cfg(target_os = "macos")]
    let builder = builder
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true)
        .traffic_light_position(tauri::LogicalPosition::new(19.0, 17.0));
    let _window = navigation::guard(app, builder).build()?;
    // The menu bar belongs to the main window on Windows and Linux.
    #[cfg(not(target_os = "macos"))]
    _window.remove_menu()?;
    Ok(())
}
