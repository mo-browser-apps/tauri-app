//! The application menu. On macOS About, Check for Updates, Send Feedback and Settings live in the
//! app menu; on Windows and Linux Settings is in File, and the others in Help. About opens Settings
//! on its About page. An item without a case in `handle` is a renderer command: its id
//! reaches the main window as a `menu-command` event (`ipc.menu.onCommand` in src/lib/ipc.ts).

use tauri::{
    AppHandle, Emitter, Manager, Wry,
    menu::{IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu},
};

use crate::{MenuCommand, feedback, settings, updates};

pub fn install(app: &AppHandle) -> tauri::Result<()> {
    let name = &app.package_info().name;
    let about = MenuItem::with_id(app, "about", format!("About {name}"), true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings…", true, Some("CmdOrCtrl+,"))?;
    let check_for_updates = MenuItem::with_id(
        app,
        "check-for-updates",
        "Check for Updates…",
        true,
        None::<&str>,
    )?;
    let send_feedback =
        MenuItem::with_id(app, "send-feedback", "Send Feedback…", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &separator,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;
    // Without an update key and server, the app has no Check for Updates; without a feedback
    // endpoint, no Send Feedback.
    let mut extras: Vec<&dyn IsMenuItem<Wry>> = vec![];
    if updates::enabled(app) {
        extras.push(&check_for_updates);
    }
    if feedback::enabled() {
        extras.push(&send_feedback);
    }

    #[cfg(target_os = "macos")]
    let menu = {
        let hide = PredefinedMenuItem::hide(app, None)?;
        let hide_others = PredefinedMenuItem::hide_others(app, None)?;
        let show_all = PredefinedMenuItem::show_all(app, None)?;
        let quit = PredefinedMenuItem::quit(app, None)?;
        let mut items: Vec<&dyn IsMenuItem<Wry>> = vec![&about];
        items.extend(extras);
        items.extend::<[&dyn IsMenuItem<Wry>; 8]>([
            &separator,
            &settings,
            &separator,
            &hide,
            &hide_others,
            &show_all,
            &separator,
            &quit,
        ]);
        let window = Submenu::with_items(
            app,
            "Window",
            true,
            &[
                &PredefinedMenuItem::minimize(app, None)?,
                &PredefinedMenuItem::maximize(app, None)?,
            ],
        )?;
        window.set_as_windows_menu_for_nsapp()?;
        Menu::with_items(
            app,
            &[
                &Submenu::with_items(app, name, true, &items)?,
                &Submenu::with_items(
                    app,
                    "File",
                    true,
                    &[&PredefinedMenuItem::close_window(app, None)?],
                )?,
                &edit,
                &Submenu::with_items(
                    app,
                    "View",
                    true,
                    &[&PredefinedMenuItem::fullscreen(app, None)?],
                )?,
                &window,
            ],
        )?
    };

    #[cfg(not(target_os = "macos"))]
    let menu = {
        let close = PredefinedMenuItem::close_window(app, None)?;
        let mut help = extras;
        if !help.is_empty() {
            help.push(&separator);
        }
        help.push(&about);
        Menu::with_items(
            app,
            &[
                &Submenu::with_items(app, "File", true, &[&settings, &separator, &close])?,
                &edit,
                &Submenu::with_items(app, "Help", true, &help)?,
            ],
        )?
    };

    app.set_menu(menu)?;
    Ok(())
}

pub fn handle(app: &AppHandle, event: MenuEvent) {
    let app = app.clone();
    let id = event.id().as_ref().to_owned();
    // Off the menu's thread: it builds windows and waits on dialogs.
    tauri::async_runtime::spawn(async move {
        let result = match id.as_str() {
            "about" => settings::open(&app, "about"),
            "settings" => settings::open(&app, "general"),
            "check-for-updates" => {
                let parent = app
                    .get_webview_window("settings")
                    .or(app.get_webview_window("main"));
                updates::check(&app, parent, true).await;
                Ok(())
            }
            // A renderer command, but its dialog needs the main window in front.
            "send-feedback" => crate::dispatch_menu_command(
                app.clone(),
                MenuCommand {
                    command: id.clone(),
                },
            ),
            _ => app.emit_to("main", "menu-command", MenuCommand { command: id }),
        };
        if let Err(error) = result {
            eprintln!("Menu command failed: {error}");
        }
    });
}
