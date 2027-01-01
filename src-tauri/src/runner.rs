use discord_sdk::activity::ActivityBuilder;
use tokio::time::timeout;

use crate::rpc::{self, Client};
use serde::Deserialize;

/// Activity sent by the interface. Only `app_id` is required.
#[derive(Deserialize)]
pub struct ActivityParams {
    pub app_id: String,
    pub details: Option<String>,
    pub state: Option<String>,
    #[serde(rename = "largeImageKey")]
    pub large_image_key: Option<String>,
    #[serde(rename = "largeImageText")]
    pub large_image_text: Option<String>,
    pub timestamp: Option<i64>,
    /// 0: playing, 2: listening, 3: watching, 5: competing.
    pub activity_kind: Option<i32>,
}

pub struct CreateActivityResult {
    pub activity: ActivityBuilder,
    pub app_id: u64,
}

fn to_app_id(app_id: &str) -> Result<u64, std::num::ParseIntError> {
    app_id.parse::<u64>().map_err(|e| {
        eprintln!("Failed to parse app_id: {}", e);
        std::num::ParseIntError::from(e)
    })
}

pub fn parse_activity_json(activity_json: &str) -> Result<ActivityParams, String> {
    serde_json::from_str(activity_json).map_err(|e| {
        eprintln!("Failed to parse activity JSON: {}", e);
        format!("Failed to parse activity JSON: {}", e)
    })
}

/// Converts the activity sent by the interface into the format expected by Discord.
pub fn create_activity(activity_json: String) -> Result<CreateActivityResult, String> {
    let activity: ActivityParams = parse_activity_json(&activity_json)?;

    let app_id: u64 = to_app_id(&activity.app_id).map_err(|e| {
        eprintln!("Failed to parse app_id: {}", e);
        format!("Failed to parse app_id: {}", e)
    })?;

    let details = activity.details.unwrap_or_default();
    let state = activity.state.unwrap_or_default();
    let large_image_key = activity.large_image_key.unwrap_or_default();
    let large_image_text = activity.large_image_text;
    let timestamp = activity.timestamp;
    let activity_kind = activity.activity_kind.unwrap_or(0);

    let mut rp: discord_sdk::activity::ActivityBuilder =
        rpc::ds::activity::ActivityBuilder::default();

    if Some(activity_kind) != None {
        if activity_kind == 0 {
            rp = rp.kind(rpc::ds::activity::ActivityKind::Playing);
        } else if activity_kind == 2 {
            rp = rp.kind(rpc::ds::activity::ActivityKind::Listening);
        } else if activity_kind == 3 {
            rp = rp.kind(rpc::ds::activity::ActivityKind::Watching);
        } else if activity_kind == 5 {
            rp = rp.kind(rpc::ds::activity::ActivityKind::Competing);
        } else {
            rp = rp.kind(rpc::ds::activity::ActivityKind::Playing);
        }
    }

    if !details.is_empty() {
        rp = rp.details(details);
    }

    if !state.is_empty() {
        rp = rp.state(state);
    }

    if let Some(ts) = timestamp {
        rp = rp.start_timestamp(ts as i64);
    }

    if !large_image_key.is_empty() {
        rp = rp
            .assets(rpc::ds::activity::Assets::default().large(&large_image_key, large_image_text));
    }

    Ok(CreateActivityResult {
        activity: rp,
        app_id: app_id,
    })
}

/// Connects to Discord and displays the activity on the profile.
///
/// Succeeds only once Discord has accepted the activity.
pub async fn set_activity(activity_json: String) -> Result<Client, String> {
    let activity_result: CreateActivityResult = create_activity(activity_json)?;
    let app_id: i64 = activity_result.app_id as i64;
    let activity_builder = activity_result.activity;

    let client = rpc::make_client(app_id, rpc::ds::Subscriptions::ACTIVITY).await?;

    let answer = timeout(
        rpc::ANSWER_TIMEOUT,
        client.discord.update_activity(activity_builder),
    )
    .await;

    let problem = match answer {
        Ok(Ok(_)) => return Ok(client),
        Ok(Err(e)) => format!("Failed to update activity: {}", e),
        Err(_) => rpc::DISCORD_SILENT.to_string(),
    };
    client.close();
    Err(problem)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};

    /// First name tried by the Discord library.
    const PIPE: &str = r"\\.\pipe\discord-ipc-0";

    fn set_test_activity() -> impl std::future::Future<Output = Result<Client, String>> {
        set_activity(r#"{"app_id":"1"}"#.to_string())
    }

    /// Reads a message: type and length (4 bytes each), then the JSON text.
    async fn read_message(pipe: &mut NamedPipeServer) -> Option<Value> {
        let _kind = pipe.read_u32_le().await.ok()?;
        let length = pipe.read_u32_le().await.ok()?;
        let mut text = vec![0; length as usize];
        pipe.read_exact(&mut text).await.ok()?;
        serde_json::from_slice(&text).ok()
    }

    async fn write_message(pipe: &mut NamedPipeServer, message: Value) {
        let text = message.to_string();
        let mut bytes = 1u32.to_le_bytes().to_vec();
        bytes.extend((text.len() as u32).to_le_bytes());
        bytes.extend(text.as_bytes());
        pipe.write_all(&bytes).await.unwrap();
    }

    /// Plays the part of Discord until `stop` is received, then closes.
    async fn fake_discord(mut pipe: NamedPipeServer, stop: tokio::sync::oneshot::Receiver<()>) {
        let conversation = async {
            pipe.connect().await.unwrap();
            read_message(&mut pipe).await.expect("presentation of the client");
            let ready = json!({
                "cmd": "DISPATCH", "evt": "READY", "nonce": null,
                "data": {
                    "v": 1,
                    "config": {
                        "cdn_host": "cdn.discordapp.com",
                        "api_endpoint": "//discord.com/api",
                        "environment": "production",
                    },
                    "user": { "id": "1", "username": "test", "discriminator": "0", "avatar": null, "bot": false },
                },
            });
            write_message(&mut pipe, ready).await;

            while let Some(message) = read_message(&mut pipe).await {
                if message["cmd"] == "SET_ACTIVITY" {
                    let answer = json!({ "cmd": "SET_ACTIVITY", "evt": null, "nonce": message["nonce"], "data": null });
                    write_message(&mut pipe, answer).await;
                }
            }
        };
        tokio::select! { _ = conversation => {}, _ = stop => {} }
    }

    /// The three situations share the same pipe, so they are tested one by one.
    #[test]
    fn is_connected_only_when_discord_answers() {
        if rpc::is_discord_open() {
            eprintln!("Test skipped: close Discord to run it.");
            return;
        }

        tauri::async_runtime::block_on(async {
            // Discord closed
            let refused = set_test_activity().await;
            assert_eq!(refused.err().as_deref(), Some(rpc::DISCORD_CLOSED));

            // Discord open, but it never answers
            let silent = ServerOptions::new().create(PIPE).unwrap();
            let refused = set_test_activity().await;
            assert_eq!(refused.err().as_deref(), Some(rpc::DISCORD_SILENT));
            drop(silent);

            // Discord answers, then closes
            let pipe = ServerOptions::new().create(PIPE).unwrap();
            let (stop, stopped) = tokio::sync::oneshot::channel();
            let discord = tokio::spawn(fake_discord(pipe, stopped));

            let client = set_test_activity().await.expect("connected");
            let closed = rpc::wait_until_closed(client.wheel.user());
            tokio::pin!(closed);
            let wait = std::time::Duration::from_millis(300);
            assert!(timeout(wait, &mut closed).await.is_err(), "closed too early");

            stop.send(()).unwrap();
            discord.await.unwrap();
            let wait = std::time::Duration::from_secs(5);
            assert!(timeout(wait, &mut closed).await.is_ok(), "the end was not noticed");
            client.close();
        });
    }
}
