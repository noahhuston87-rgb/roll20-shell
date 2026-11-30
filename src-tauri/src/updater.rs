//! Auto-update: on launch, check GitHub Releases for a newer signed build.
//! If one exists, ask the user; on "Update now" download, install and restart.

use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_updater::UpdaterExt;

pub fn spawn_check(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        if let Err(e) = check_and_prompt(app).await {
            eprintln!("update check failed: {e}");
        }
    });
}

async fn check_and_prompt(app: AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let Some(update) = app.updater()?.check().await? else {
        return Ok(());
    };

    let current = app.package_info().version.to_string();
    let accepted = app
        .dialog()
        .message(format!(
            "A new version of Roll20 is available ({} → {}).\n\nInstall it now? The app will restart.",
            current, update.version
        ))
        .title("Update available")
        .kind(MessageDialogKind::Info)
        .buttons(MessageDialogButtons::OkCancelCustom(
            "Update now".into(),
            "Later".into(),
        ))
        .blocking_show();

    if accepted {
        update.download_and_install(|_, _| {}, || {}).await?;
        app.restart();
    }
    Ok(())
}
