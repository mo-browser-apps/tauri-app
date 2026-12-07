//! Send Feedback (the menu and Settings, About): sends what the user typed to Drover. Feedback is on
//! only in a build made with `DROVER_FEEDBACK_URL` and `DROVER_FEEDBACK_KEY` set; Drover's release
//! workflow sets both for an app that takes feedback. Sent from here, not the renderer: the content
//! security policy keeps the renderer off other hosts.

use std::time::Duration;

use serde::Deserialize;
use serde_json::json;
use tauri::AppHandle;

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

pub fn enabled() -> bool {
    TARGET.is_some()
}

/// What the user typed in the form; nothing else is sent but the app version, OS and architecture.
#[derive(Deserialize)]
pub struct Feedback {
    text: String,
    category: Option<String>,
    email: Option<String>,
}

/// Checks the form as the ingest endpoint does; the error is shown to the user.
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
    if let Some(email) = &feedback.email {
        let valid = email.len() <= MAX_EMAIL
            && !email.contains(char::is_whitespace)
            && email.split_once('@').is_some_and(|(name, domain)| {
                !name.is_empty() && domain.contains('.') && !domain.contains('@')
            });
        if !valid {
            return Err("Enter a valid email address, or leave it empty.".into());
        }
    }
    Ok(feedback)
}

#[tauri::command]
pub async fn send_feedback(app: AppHandle, feedback: Feedback) -> Result<(), String> {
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
    match sent {
        Ok(response) if response.status() == reqwest::StatusCode::ACCEPTED => Ok(()),
        Ok(response) => {
            eprintln!("Feedback refused: {}", response.status());
            Err("Couldn't send your feedback. Try again later.".into())
        }
        Err(error) => {
            eprintln!("Couldn't send feedback: {error}");
            Err("Couldn't send your feedback. Check your connection and try again.".into())
        }
    }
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
        assert!(form("Hi", None, Some("me@localhost")).is_err());
    }
}
