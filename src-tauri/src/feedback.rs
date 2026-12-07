//! Send Feedback (the menu and Settings, About): its window, and sending what the user typed to
//! Drover. Feedback is on only in a build made with `DROVER_FEEDBACK_URL` and `DROVER_FEEDBACK_KEY`
//! set; Drover's release workflow sets both for an app that takes feedback. Sent from here, not the
//! renderer: the content security policy keeps the renderer off other hosts.

use std::{sync::LazyLock, time::Duration};

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::navigation;

/// The ingest endpoint, ending in `/v1`, and the app's key there; the key is not a secret.
const TARGET: Option<(&str, &str)> = match (
    option_env!("DROVER_FEEDBACK_URL"),
    option_env!("DROVER_FEEDBACK_KEY"),
) {
    (Some(url), Some(key)) if !url.is_empty() && !key.is_empty() => Some((url, key)),
    _ => None,
};

const MAX_TEXT: usize = 5000;
const MAX_EMAIL: usize = 254;
const CATEGORIES: [&str; 4] = ["bug", "feature", "question", "other"];
/// Drover's email check (zod's `z.email()`); the form (src/components/feedback) applies it too.
static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:[A-Za-z0-9_'+\-]+\.)*[A-Za-z0-9_'+\-]*[A-Za-z0-9_+-]@(?:[A-Za-z0-9][A-Za-z0-9\-]*\.)+[A-Za-z]{2,}$")
        .expect("a valid pattern")
});

pub fn enabled() -> bool {
    TARGET.is_some()
}

/// Opens the Send Feedback window (the renderer's `#/feedback`), or brings the open one forward
/// with its draft. Call it off the main thread: building a window there can deadlock on Windows.
pub fn open(app: &AppHandle) -> tauri::Result<()> {
    if !enabled() {
        return Ok(());
    }
    if let Some(window) = app.get_webview_window("feedback") {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    let url = WebviewUrl::App("index.html#/feedback".into());
    // A small form with the native titlebar on every platform.
    let builder = WebviewWindowBuilder::new(app, "feedback", url)
        .title("Send Feedback")
        .inner_size(440.0, 560.0)
        .resizable(false)
        .center();
    let _window = navigation::guard(app, builder).build()?;
    // The menu bar belongs to the main window on Windows and Linux.
    #[cfg(not(target_os = "macos"))]
    _window.remove_menu()?;
    Ok(())
}

/// What the user typed in the form; nothing else is sent but the app version, OS and architecture.
#[derive(Deserialize)]
pub struct Feedback {
    text: String,
    category: Option<String>,
    email: Option<String>,
}

/// Checks the form as the ingest endpoint does.
fn validate(mut feedback: Feedback) -> Result<Feedback, String> {
    feedback.text = feedback.text.trim().into();
    // UTF-16 units, as the endpoint and the form's maxLength count them.
    let length = feedback.text.encode_utf16().count();
    if length == 0 || length > MAX_TEXT {
        return Err("Write a message of up to 5,000 characters.".into());
    }
    if feedback
        .category
        .as_deref()
        .is_some_and(|category| !CATEGORIES.contains(&category))
    {
        return Err("Pick a category from the list.".into());
    }
    feedback.email = feedback
        .email
        .map(|email| email.trim().to_owned())
        .filter(|email| !email.is_empty());
    if let Some(email) = &feedback.email
        && (email.len() > MAX_EMAIL || !EMAIL.is_match(email))
    {
        return Err("Enter a valid email address, or leave it empty.".into());
    }
    Ok(feedback)
}

/// How sending went: `Refused` when Drover answered but didn't take it, `Offline` without an answer.
#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Sent {
    Sent,
    Refused,
    Offline,
}

#[tauri::command]
pub async fn send_feedback(app: AppHandle, feedback: Feedback) -> Result<Sent, String> {
    let Some((url, key)) = TARGET else {
        return Err("This build doesn't send feedback.".into());
    };
    let feedback = validate(feedback)?;
    let arch = match std::env::consts::ARCH {
        "x86_64" => Some("x64"),
        "aarch64" => Some("arm64"),
        _ => None,
    };
    let mut body = json!({
        "type": "feedback",
        "key": key,
        "version": app.package_info().version.to_string(),
        "system": { "os": std::env::consts::OS },
        "runtime": { "tauri": tauri::VERSION },
        "text": feedback.text,
    });
    // Left out, not null, when absent: the endpoint refuses null.
    if let Some(arch) = arch {
        body["system"]["arch"] = arch.into();
    }
    if let Some(category) = feedback.category {
        body["category"] = category.into();
    }
    if let Some(email) = feedback.email {
        body["email"] = email.into();
    }
    // reqwest's rustls comes without a crypto provider (as tauri-plugin-updater takes it): add ring.
    let _ = rustls::crypto::ring::default_provider().install_default();
    let sent = reqwest::Client::new()
        .post(url)
        .timeout(Duration::from_secs(30))
        .json(&body)
        .send()
        .await;
    Ok(match sent {
        Ok(response) if response.status() == reqwest::StatusCode::ACCEPTED => Sent::Sent,
        Ok(response) => {
            eprintln!("Feedback refused: {}", response.status());
            Sent::Refused
        }
        Err(error) => {
            eprintln!("Couldn't send feedback: {error}");
            Sent::Offline
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(text: &str, category: Option<&str>, email: Option<&str>) -> Result<Feedback, String> {
        validate(Feedback {
            text: text.into(),
            category: category.map(Into::into),
            email: email.map(Into::into),
        })
    }

    #[test]
    fn checks_the_form_as_the_endpoint_does() {
        let sent = form("  Hi  ", Some("bug"), Some(" me@example.com ")).unwrap();
        assert_eq!(
            (sent.text.as_str(), sent.email.as_deref()),
            ("Hi", Some("me@example.com"))
        );
        assert!(form("Hi", None, Some("  ")).unwrap().email.is_none());
        assert!(form("   ", None, None).is_err());
        assert!(form(&"a".repeat(MAX_TEXT + 1), None, None).is_err());
        // An emoji is two UTF-16 units, as the endpoint counts them.
        assert!(form(&"😀".repeat(MAX_TEXT / 2 + 1), None, None).is_err());
        assert!(form("Hi", Some("praise"), None).is_err());
        for email in ["first.o'neil+tag@mail.example-site.co", "a_b-c@x1.io"] {
            assert!(form("Hi", None, Some(email)).is_ok(), "{email}");
        }
        for email in [
            "me@localhost",
            ".me@example.com",
            "me.@example.com",
            "m..e@example.com",
            "me'@example.com",
            "me@-example.com",
            "me@example.c0m",
            "me@example.c",
            "me@@example.com",
            "m e@example.com",
            "mé@example.com",
        ] {
            assert!(form("Hi", None, Some(email)).is_err(), "{email}");
        }
        let long = format!("{}@example.com", "a".repeat(MAX_EMAIL - 11));
        assert!(form("Hi", None, Some(&long)).is_err());
        assert!(form("Hi", None, Some(&long[1..])).is_ok());
    }
}
