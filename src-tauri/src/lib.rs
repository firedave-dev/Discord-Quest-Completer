//! Rust side of the application: everything the interface cannot do by itself,
//! such as creating files, starting and stopping processes, or downloading the
//! list of games.
//!
//! Each function marked `#[tauri::command]` can be called from the interface.

use once_cell::sync::OnceCell;
use std::env;
use std::path::Path;
use std::sync::Mutex;
use tauri::{path::BaseDirectory, AppHandle, Emitter, Listener, Manager};

mod rpc;
mod runner;

/// Connection to Discord used by Rich Presence, when there is one.
static DISCORD_CLIENT: OnceCell<Mutex<Option<rpc::Client>>> = OnceCell::new();

fn get_discord_client() -> &'static Mutex<Option<rpc::Client>> {
    DISCORD_CLIENT.get_or_init(|| Mutex::new(None))
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

/// Keeps only the digits of a Discord identifier.
///
/// The identifier is used as a folder name. Without this check, a value such as
/// `../../evil` would write outside the application folder.
fn safe_app_id(app_id: &str) -> String {
    let cleaned: String = app_id.chars().filter(|c| c.is_ascii_digit()).collect();
    if cleaned.is_empty() {
        "0".to_string()
    } else {
        cleaned
    }
}

/// Folder of a simulated game: `games/<app_id>/`, next to the application.
fn game_root(app_id: &str) -> std::path::PathBuf {
    let exe_path: std::path::PathBuf = env::current_exe().unwrap_or_default();
    let exe_dir = exe_path.parent().unwrap_or_else(|| Path::new("")).to_path_buf();
    exe_dir.join("games").join(safe_app_id(app_id))
}

/// Turns one part of a path into a valid Windows folder or file name.
///
/// The interface already does this, but the names come from the internet: they
/// are checked again just before being used.
fn sanitize_segment(segment: &str) -> String {
    segment
        .chars()
        .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') && !c.is_control())
        .collect::<String>()
        .trim()
        .trim_end_matches(['.', ' '])
        .to_string()
}

/// Splits a path into valid folder and file names.
///
/// `..` is removed so that the path cannot leave the folder of the game.
fn safe_segments(path: &str) -> Vec<String> {
    path.split(['/', '\\'])
        .map(sanitize_segment)
        .filter(|segment| !segment.is_empty() && segment != "." && segment != "..")
        .collect()
}

/// Folder of the simulation file, including the one given by Discord
/// (for example `foundation` in `foundation/foundation.exe`).
fn game_folder(app_id: &str, path: &str) -> std::path::PathBuf {
    let mut folder = game_root(app_id);
    for segment in safe_segments(path) {
        folder.push(segment);
    }
    folder
}

/// Full path of the simulation file.
///
/// Used both to create the file and to start it, so the two always match.
fn game_executable_path(
    app_id: &str,
    path: &str,
    executable_name: &str,
) -> Result<std::path::PathBuf, String> {
    let mut full = game_folder(app_id, path);
    let segments = safe_segments(executable_name);
    if segments.is_empty() {
        return Err(format!("unusable executable name: {:?}", executable_name));
    }
    for segment in segments {
        full.push(segment);
    }
    Ok(full)
}

/// Banner and icon of a game. These files are optional.
fn game_banner_path(app_id: &str) -> std::path::PathBuf {
    game_root(app_id).join("banner.png")
}

fn game_icon_path(app_id: &str) -> std::path::PathBuf {
    game_root(app_id).join("icon.png")
}

/// Downloads an image from Discord and saves it to `destination`.
///
/// Returns `false` if the image is not available. This is not an error: the
/// simulation window can be displayed without it.
async fn download_discord_art(
    app_id: &str,
    hash: &str,
    size: u32,
    destination: &Path,
) -> bool {
    if hash.is_empty() {
        return false;
    }
    if destination.is_file() {
        return true;
    }

    let url = format!(
        "https://cdn.discordapp.com/app-icons/{}/{}.png?size={}",
        safe_app_id(app_id),
        hash,
        size
    );

    let bytes = match tauri_plugin_http::reqwest::get(&url).await {
        Ok(res) if res.status().is_success() => match res.bytes().await {
            Ok(bytes) => bytes,
            Err(e) => {
                println!("Game art body failed ({}): {}", e, url);
                return false;
            }
        },
        Ok(res) => {
            println!("Game art unavailable ({}): {}", res.status(), url);
            return false;
        }
        Err(e) => {
            println!("Game art request failed ({}): {}", e, url);
            return false;
        }
    };

    if let Some(parent) = destination.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    match std::fs::write(destination, &bytes) {
        Ok(_) => {
            println!("Game art saved to {:?}", destination);
            true
        }
        Err(e) => {
            println!("Failed to save game art: {}", e);
            false
        }
    }
}

/// Downloads the banner and the icon of a game.
///
/// A game without a banner uses its icon instead.
async fn download_game_art(
    app_id: &str,
    icon_hash: Option<String>,
    cover_image_hash: Option<String>,
) {
    let icon_hash = icon_hash.unwrap_or_default();
    let cover_hash = cover_image_hash.unwrap_or_default();

    let banner_hash = if cover_hash.is_empty() {
        icon_hash.as_str()
    } else {
        cover_hash.as_str()
    };

    download_discord_art(app_id, banner_hash, 600, &game_banner_path(app_id)).await;
    download_discord_art(app_id, &icon_hash, 256, &game_icon_path(app_id)).await;
}

/// Finds `src-win.exe`, the small program that is copied for each simulated game.
///
/// It is normally in the `data` folder. During development, it is taken directly
/// from `src-tauri/resources`.
fn resolve_template_executable(handle: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    let exe_path: std::path::PathBuf = env::current_exe().unwrap_or_default();
    let exe_dir = exe_path.parent().unwrap_or_else(|| Path::new("")).to_path_buf();

    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(resource) = handle.path().resolve("data/src-win.exe", BaseDirectory::Resource) {
        candidates.push(resource);
    }
    candidates.push(exe_dir.join("data").join("src-win.exe"));
    candidates.push(exe_dir.join("template.exe"));
    #[cfg(debug_assertions)]
    candidates.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("resources").join("src-win.exe"));

    if let Some(found) = candidates.iter().find(|p| p.is_file()) {
        return Ok(found.clone());
    }

    Err(format!(
        "src-win.exe not found (searched in: {})",
        candidates
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    ))
}

#[tauri::command(rename_all = "snake_case")]
async fn create_fake_game(
    handle: tauri::AppHandle,
    path: &str,
    executable_name: &str,
    path_len: i64,
    app_id: String,
    icon_hash: Option<String>,
    cover_image_hash: Option<String>,
) -> Result<String, String> {
    let _ = path_len;

    let target_executable_path = game_executable_path(&app_id, path, executable_name)
        .map_err(|e| format!("Failed to copy dummy executable: {}", e))?;

    println!("Game full path: {:?}", target_executable_path);

    let parent = target_executable_path
        .parent()
        .unwrap_or_else(|| Path::new(""));
    if let Err(e) = std::fs::create_dir_all(parent) {
        return Err(format!(
            "Failed to create game folder {}: {}",
            parent.display(),
            e
        ));
    }

    let template_path = resolve_template_executable(&handle)
        .map_err(|e| format!("Failed to copy dummy executable: {}", e))?;

    println!("Creating dummy game executable from: {:?}", template_path);
    std::fs::copy(&template_path, &target_executable_path).map_err(|e| {
        format!(
            "Failed to copy dummy executable ({} -> {}): {}",
            template_path.display(),
            target_executable_path.display(),
            e
        )
    })?;

    download_game_art(&app_id, icon_hash, cover_image_hash).await;

    Ok(format!(
        "Dummy executable copied to: {:?}",
        target_executable_path
    ))
}

#[tauri::command(rename_all = "snake_case")]
async fn run_background_process(
    name: &str,
    path: &str,
    executable_name: &str,
    path_len: i64,
    app_id: String,
    language: String,
) -> Result<String, String> {
    let _ = path_len;

    let executable_path = game_executable_path(&app_id, path, executable_name)
        .map_err(|e| format!("Failed to start process: {}", e))?;
    let working_dir = executable_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| game_root(&app_id));

    if !executable_path.is_file() {
        return Err(format!(
            "Failed to start process: file not found: {}",
            executable_path.display()
        ));
    }

    let mut command = std::process::Command::new(&executable_path);
    command.args(["--title", name, "--lang", &language]);

    let banner_path = game_banner_path(&app_id);
    if banner_path.is_file() {
        command.arg("--image").arg(&banner_path);
    }

    let icon_path = game_icon_path(&app_id);
    if icon_path.is_file() {
        command.arg("--icon").arg(&icon_path);
    }

    match command
        .current_dir(&working_dir)
        .spawn()
    {
        Ok(_) => Ok("Process started successfully".to_string()),
        Err(e) => Err(format!("Failed to start process: {}", e)),
    }
}

#[tauri::command(rename_all = "snake_case")]
async fn stop_process(exec_name: String) -> Result<(), String> {
    let output = std::process::Command::new("taskkill")
        .arg("/F")
        .arg("/IM")
        .arg(exec_name)
        .output()
        .map_err(|e| format!("Failed to execute taskkill: {}", e))?;

    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "Failed to stop process: {}",
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}

/// Shows a game on the Discord profile without starting a process.
///
/// The connection stays open until the interface sends the `event_disconnect` event.
#[tauri::command(rename_all = "snake_case")]
fn connect_to_discord_rpc_3(handle: AppHandle, activity_json: String, action: String) {
    let app = handle.clone();

    let event_connecting = "client_connecting";
    let event_connected = "client_connected";
    let event_disconnect = "event_disconnect";
    let event_connect = "event_connect";

    let activity = runner::parse_activity_json(&activity_json).unwrap();

    let connecting_payload = serde_json::json!({
        "app_id": activity.app_id,
    });

    let client_option = {
        let mut client_guard = get_discord_client().lock().unwrap();
        client_guard.take()
    };

    let task = tauri::async_runtime::spawn(async move {
        handle
            .emit(event_connecting, connecting_payload)
            .unwrap_or_else(|e| eprintln!("Failed to emit event: {}", e));

        let client = runner::set_activity(activity_json)
            .await
            .map_err(|e| {
                println!("Failed to set activity: {}", e);
            })
            .unwrap();

        let connected_payload = serde_json::json!({
            "app_id": activity.app_id,
        });

        {
            let mut client_guard = get_discord_client().lock().unwrap();
            *client_guard = Some(client);
        }

        handle
            .emit(event_connected, connected_payload)
            .unwrap_or_else(|e| {
                eprintln!("Failed to emit event: {}", e);
            });

        handle.listen(event_disconnect, move |_| {
            println!("Disconnecting from Discord RPC inner");
            let disconnect_task = tauri::async_runtime::spawn(async move {
                let client_option = {
                    let mut client_guard = get_discord_client().lock().unwrap();
                    client_guard.take()
                };
                if let Some(client) = client_option {
                    client.discord.disconnect().await;
                    println!("Disconnected from Discord RPC inner");
                }
            });
        });
    });

    app.listen(event_disconnect, move |_| {
        println!("Disconnecting from Discord RPC...");
        task.abort();
    });
}

/// Copy of the Discord list of games, hosted by the original project.
///
/// To host your own copy, run the workflow `.github/workflows/pages.yaml` in
/// your repository, then replace this address with
/// `https://<user>.github.io/<repository>/detectable.json`. The domain must also
/// be allowed in `src-tauri/capabilities/default.json`.
const GAMELIST_MIRROR_URL: &str =
    "https://markterence.github.io/discord-quest-completer/detectable.json";

/// Official list of the games Discord can detect.
const GAMELIST_DISCORD_URL: &str = "https://discord.com/api/applications/detectable";

#[tauri::command(rename_all = "snake_case")]
async fn fetch_gamelist_gh_mirror() -> tauri::ipc::Response {
    let res = tauri_plugin_http::reqwest::get(GAMELIST_MIRROR_URL).await;
    tauri::ipc::Response::new(res.unwrap().text().await.unwrap())
}

#[tauri::command(rename_all = "snake_case")]
async fn fetch_gamelist_from_discord() -> tauri::ipc::Response {
    let res = tauri_plugin_http::reqwest::get(GAMELIST_DISCORD_URL).await;
    tauri::ipc::Response::new(res.unwrap().text().await.unwrap())
}


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            create_fake_game,
            stop_process,
            connect_to_discord_rpc_3,
            run_background_process,
            fetch_gamelist_gh_mirror,
            fetch_gamelist_from_discord
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Path inside the folder of the game, written with `/`.
    fn relative(app_id: &str, path: &str, executable_name: &str) -> String {
        let full = game_executable_path(app_id, path, executable_name).expect("valid path");
        full.strip_prefix(game_root(app_id))
            .expect("inside the game folder")
            .to_string_lossy()
            .replace('\\', "/")
    }

    #[test]
    fn keeps_the_folder_given_by_discord() {
        assert_eq!(
            relative("1", "foundation", "foundation.exe"),
            "foundation/foundation.exe"
        );
    }

    #[test]
    fn accepts_an_executable_without_a_folder() {
        assert_eq!(relative("1", "", "minecraft.windows.exe"), "minecraft.windows.exe");
    }

    #[test]
    fn accepts_deeply_nested_folders() {
        assert_eq!(
            relative("1", "minecraft/runtime/jre-x64/1.8.0_25/bin", "javaw.exe"),
            "minecraft/runtime/jre-x64/1.8.0_25/bin/javaw.exe"
        );
    }

    #[test]
    fn removes_the_discord_prefix() {
        // Windows does not allow `>` in a file name.
        assert_eq!(relative("1", "", ">hl2.exe"), "hl2.exe");
    }

    #[test]
    fn keeps_non_latin_names() {
        assert_eq!(
            relative("1", "\u{6d41}\u{4ea1}\u{9ed1}\u{9053}", "pathofexilesteam.exe"),
            "\u{6d41}\u{4ea1}\u{9ed1}\u{9053}/pathofexilesteam.exe"
        );
    }

    #[test]
    fn never_leaves_the_game_folder() {
        assert_eq!(relative("1", "../../windows", "cmd.exe"), "windows/cmd.exe");
        // `C:` loses its `:` and becomes an ordinary folder name.
        assert_eq!(
            relative("1", "C:/Windows/System32", "cmd.exe"),
            "C/Windows/System32/cmd.exe"
        );

        for path in ["../../windows", "C:/Windows/System32", "..", "/", "\\\\server\\share"] {
            let full = game_executable_path("1", path, "cmd.exe").unwrap();
            assert!(
                full.starts_with(game_root("1")),
                "{} is outside the game folder",
                full.display()
            );
        }
    }

    #[test]
    fn rejects_an_empty_name() {
        assert!(game_executable_path("1", "game", "").is_err());
        assert!(game_executable_path("1", "game", "??").is_err());
    }

    #[test]
    fn keeps_every_digit_of_the_identifier() {
        // Discord identifiers are too long for a JavaScript number, which would
        // change their last digits. They must be handled as text from end to end.
        let id = "446061700496621578";
        assert!(
            game_root(id).ends_with(id),
            "expected a folder ending with {id}, got {:?}",
            game_root(id)
        );
    }

    #[test]
    fn rejects_an_identifier_that_is_not_a_number() {
        assert_eq!(safe_app_id("../../evil"), "0");
        assert_eq!(safe_app_id("446061700496621578"), "446061700496621578");
        assert_eq!(safe_app_id("44a6/0b6"), "44606");
        assert!(game_root("../../Windows").ends_with("0"));
    }

    #[test]
    fn creates_and_starts_the_same_file() {
        let created = game_executable_path("42", "win64", "gmod.exe").unwrap();
        let launched = game_executable_path("42", "win64", "gmod.exe").unwrap();
        assert_eq!(created, launched);
        assert_eq!(launched.parent().unwrap(), game_folder("42", "win64"));
    }
}
