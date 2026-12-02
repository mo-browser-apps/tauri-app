//! App updates through tauri-plugin-updater: a check at startup (Settings, General) and on demand
//! (Settings, About and the menu). Updates are on only when tauri.conf.json has both
//! `plugins.updater.pubkey` and `plugins.updater.endpoints`; Drover writes the key when it creates
//! the app and the endpoint into each release build.

use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use tauri::{AppHandle, Manager, WebviewWindow};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_updater::UpdaterExt;

static CHECKING: AtomicBool = AtomicBool::new(false);

pub fn enabled(app: &AppHandle) -> bool {
    let Some(config) = app.config().plugins.0.get("updater") else {
        return false;
    };
    config["pubkey"].as_str().is_some_and(|key| !key.is_empty())
        && config["endpoints"]
            .as_array()
            .is_some_and(|urls| !urls.is_empty())
}

/// The startup check, once the window has had time to load.
pub fn check_later(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(10));
        let parent = app.get_webview_window("main");
        tauri::async_runtime::block_on(check(&app, parent, false));
    });
}

/// Settings, About: Check for Updates. The outcome is reported in dialogs over the calling window.
#[tauri::command]
pub async fn check_for_updates(app: AppHandle, window: WebviewWindow) {
    check(&app, Some(window), true).await;
}

/// Checks for a newer version and offers to install it. `interactive` (the user asked) also
/// reports "up to date" and errors; the startup check stays silent unless there is an update.
pub async fn check(app: &AppHandle, parent: Option<WebviewWindow>, interactive: bool) {
    if !enabled(app) || CHECKING.swap(true, Ordering::SeqCst) {
        return;
    }
    let dialog = Dialog { app, parent };
    if let Err(error) = offer(&dialog, interactive).await {
        if interactive {
            dialog.show(
                MessageDialogKind::Error,
                "Couldn't check for updates",
                &error.to_string(),
                None,
            );
        } else {
            eprintln!("Update check failed: {error}");
        }
    }
    CHECKING.store(false, Ordering::SeqCst);
}

async fn offer(dialog: &Dialog<'_>, interactive: bool) -> tauri_plugin_updater::Result<()> {
    let app = dialog.app;
    let name = &app.package_info().name;
    let current = app.package_info().version.to_string();
    let Some(update) = app.updater()?.check().await? else {
        if interactive {
            let latest = format!("Version {current} is the latest version.");
            dialog.show(
                MessageDialogKind::Info,
                &format!("{name} is up to date"),
                &latest,
                None,
            );
        }
        return Ok(());
    };
    let version = &update.version;
    if !dialog.show(
        MessageDialogKind::Info,
        &format!("{name} {version} is available"),
        &format!("You have version {current}. Download and install the update now?"),
        Some(("Install", "Later")),
    ) {
        return Ok(());
    }
    // On Windows the installer takes over here: it closes the app and opens the new version.
    update.download_and_install(|_, _| {}, || {}).await?;
    if dialog.show(
        MessageDialogKind::Info,
        &format!("{name} {version} is installed"),
        &format!("Restart {name} to finish updating."),
        Some(("Restart Now", "Later")),
    ) {
        app.restart();
    }
    Ok(())
}

struct Dialog<'a> {
    app: &'a AppHandle,
    parent: Option<WebviewWindow>,
}

impl Dialog<'_> {
    /// Shows a message and waits; true when the user picks the first of `buttons`.
    fn show(
        &self,
        kind: MessageDialogKind,
        title: &str,
        message: &str,
        buttons: Option<(&str, &str)>,
    ) -> bool {
        let mut builder = self.app.dialog().message(message).title(title).kind(kind);
        if let Some((ok, cancel)) = buttons {
            builder = builder.buttons(MessageDialogButtons::OkCancelCustom(
                ok.into(),
                cancel.into(),
            ));
        }
        if let Some(parent) = &self.parent {
            builder = builder.parent(parent);
        }
        builder.blocking_show()
    }
}
