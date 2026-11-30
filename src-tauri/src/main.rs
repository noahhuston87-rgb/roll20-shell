// Hide the extra console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod updater;

use tauri::{WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

const START_URL: &str = "https://app.roll20.net/campaigns/search";

/// Hosts that stay inside the app window. Everything else opens in the
/// user's normal browser (wiki links, D&D Beyond, YouTube, etc.).
fn is_roll20(host: &str) -> bool {
    host == "roll20.net" || host.ends_with(".roll20.net")
}

/// Sign-in providers Roll20 can hand off to. These must stay in the app
/// window, otherwise the login finishes in the external browser and the
/// app never gets the session cookie.
fn is_login_provider(host: &str) -> bool {
    const HOSTS: &[&str] = &[
        "accounts.google.com",
        "appleid.apple.com",
        "www.facebook.com",
        "m.facebook.com",
        "discord.com",
        "challenges.cloudflare.com",
    ];
    HOSTS.contains(&host)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        // Remembers window size/position/maximized between launches.
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(|app| {
            let handle = app.handle().clone();
            WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::External(START_URL.parse().unwrap()),
            )
            .title("Roll20")
            .inner_size(1400.0, 900.0)
            .min_inner_size(900.0, 600.0)
            .on_navigation(move |url| {
                match url.host_str() {
                    Some(h) if is_roll20(h) || is_login_provider(h) => true,
                    _ if url.scheme() == "about" || url.scheme() == "blob" => true,
                    _ => {
                        let _ = handle.opener().open_url(url.as_str(), None::<&str>);
                        false
                    }
                }
            })
            .build()?;
            updater::spawn_check(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Roll20 shell");
}
