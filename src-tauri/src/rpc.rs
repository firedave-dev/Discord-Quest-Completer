use std::time::Duration;

pub use discord_sdk as ds;
use tokio::time::timeout;

/// Codes returned to the interface, which translates them (see `rich-presence.ts`).
pub const DISCORD_CLOSED: &str = "discord-closed";
pub const DISCORD_SILENT: &str = "discord-silent";

/// Longest time to wait for an answer from Discord.
#[cfg(not(test))]
pub const ANSWER_TIMEOUT: Duration = Duration::from_secs(10);
#[cfg(test)]
pub const ANSWER_TIMEOUT: Duration = Duration::from_secs(1);

/// Open connection to the Discord application running on this computer.
pub struct Client {
    pub discord: ds::Discord,
    pub wheel: ds::wheel::Wheel,
}

impl Client {
    /// Closes the connection without waiting for Discord to confirm.
    pub fn close(self) {
        tauri::async_runtime::spawn(self.discord.disconnect());
    }
}

/// Tells whether Discord is open.
///
/// Other programs talk to Discord through a "named pipe", which only exists while
/// Discord is running. Windows lists them like the files of a folder.
pub fn is_discord_open() -> bool {
    std::fs::read_dir(r"\\.\pipe\")
        .map(|pipes| {
            pipes
                .flatten()
                .any(|pipe| pipe.file_name().to_string_lossy().starts_with("discord-ipc-"))
        })
        .unwrap_or(false)
}

/// Connects to Discord on behalf of the game `app_id`.
///
/// Succeeds only once Discord has answered.
pub async fn make_client(app_id: ds::AppId, subs: ds::Subscriptions) -> Result<Client, String> {
    // The library waits for Discord for as long as it takes, so this is checked first.
    if !is_discord_open() {
        return Err(DISCORD_CLOSED.to_string());
    }

    let (wheel, handler) = ds::wheel::Wheel::new(Box::new(|err| {
        eprintln!("Discord error: {:?}", err);
    }));
    let mut user = wheel.user();

    let discord = ds::Discord::new(ds::DiscordApp::PlainId(app_id), subs, Box::new(handler))
        .map_err(|e| format!("Failed to create the Discord client: {}", e))?;
    let client = Client { discord, wheel };

    let answer = match timeout(ANSWER_TIMEOUT, user.0.changed()).await {
        Err(_) => Err(DISCORD_SILENT.to_string()),
        Ok(Err(_)) => Err("Discord refused the connection".to_string()),
        Ok(Ok(())) => match &*user.0.borrow() {
            ds::wheel::UserState::Connected(_) => Ok(()),
            ds::wheel::UserState::Disconnected(e) => Err(format!("Discord disconnected: {}", e)),
        },
    };

    match answer {
        Ok(()) => Ok(client),
        Err(e) => {
            client.close();
            Err(e)
        }
    }
}

/// Waits until the connection is lost, for example because Discord was closed.
pub async fn wait_until_closed(mut user: ds::wheel::UserSpoke) {
    while user.0.changed().await.is_ok() {
        if matches!(&*user.0.borrow(), ds::wheel::UserState::Disconnected(_)) {
            return;
        }
    }
}
