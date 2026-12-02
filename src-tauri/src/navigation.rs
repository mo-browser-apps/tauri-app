//! Links are external: they open in the user's browser, and an app window never navigates away
//! from the app or opens a popup.

use tauri::{AppHandle, Manager, Url, WebviewWindowBuilder, Wry, webview::NewWindowResponse};
use tauri_plugin_opener::OpenerExt;

pub fn guard<'a, M: Manager<Wry>>(
    app: &AppHandle,
    builder: WebviewWindowBuilder<'a, Wry, M>,
) -> WebviewWindowBuilder<'a, Wry, M> {
    let (navigating, opening) = (app.clone(), app.clone());
    builder
        .on_navigation(move |url| is_app(url) || open_external(&navigating, url))
        .on_new_window(move |url, _| {
            open_external(&opening, &url);
            NewWindowResponse::Deny
        })
}

/// The app's own pages: `tauri://localhost` on macOS and Linux, `http://tauri.localhost` on
/// Windows, and the Vite server in development.
fn is_app(url: &Url) -> bool {
    url.scheme() == "tauri"
        || url.host_str() == Some("tauri.localhost")
        || (cfg!(debug_assertions) && url.host_str() == Some("localhost"))
}

/// Opens web and mail links in the default app. Always false: the window itself stays.
fn open_external(app: &AppHandle, url: &Url) -> bool {
    if matches!(url.scheme(), "http" | "https" | "mailto")
        && let Err(error) = app.opener().open_url(url.as_str(), None::<&str>)
    {
        eprintln!("Couldn't open {url}: {error}");
    }
    false
}
