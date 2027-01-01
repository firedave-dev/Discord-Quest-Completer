//! Rich Presence: shows a game on the Discord profile without starting a process.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use tauri::{AppHandle, Emitter};

use crate::{rpc, runner};

/// Sent to the interface when the connection is lost, for example because Discord
/// was closed.
const EVENT_LOST: &str = "rich-presence-lost";

/// Current connection, with its number.
static CONNECTION: Mutex<Option<(u64, rpc::Client)>> = Mutex::new(None);

/// Gives a different number to each connection, so that the end of an old one is
/// never mistaken for the end of the current one.
static NEXT_NUMBER: AtomicU64 = AtomicU64::new(1);

/// Removes the current connection if `accept` agrees with its number.
fn take_connection(accept: impl Fn(u64) -> bool) -> Option<rpc::Client> {
    let mut connection = CONNECTION.lock().unwrap();
    match &*connection {
        Some((number, _)) if accept(*number) => connection.take().map(|(_, client)| client),
        _ => None,
    }
}

/// Shows a game on the profile. Succeeds only once Discord has accepted it.
#[tauri::command(rename_all = "snake_case")]
pub async fn connect_rich_presence(app: AppHandle, activity_json: String) -> Result<(), String> {
    disconnect_rich_presence();

    let client = runner::set_activity(activity_json).await?;
    let user = client.wheel.user();
    let number = NEXT_NUMBER.fetch_add(1, Ordering::Relaxed);
    *CONNECTION.lock().unwrap() = Some((number, client));

    tauri::async_runtime::spawn(async move {
        rpc::wait_until_closed(user).await;

        // Nothing is left to remove when the user asked for the disconnection.
        if let Some(client) = take_connection(|current| current == number) {
            client.close();
            let _ = app.emit(EVENT_LOST, ());
        }
    });

    Ok(())
}

/// Removes the game from the profile.
#[tauri::command(rename_all = "snake_case")]
pub fn disconnect_rich_presence() {
    if let Some(client) = take_connection(|_| true) {
        client.close();
    }
}
