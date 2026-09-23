// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use once_cell::sync::OnceCell;
use std::env;
use std::path::Path;
use std::sync::Mutex;
use tauri::{path::BaseDirectory, AppHandle, Emitter, Listener, Manager};

mod rpc;
mod runner;

// Global static instance of the Discord client
static DISCORD_CLIENT: OnceCell<Mutex<Option<rpc::Client>>> = OnceCell::new();

fn get_discord_client() -> &'static Mutex<Option<rpc::Client>> {
    DISCORD_CLIENT.get_or_init(|| Mutex::new(None))
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

/// Identifiant d'application reduit a ce qui est sur dans un chemin.
///
/// Les identifiants Discord sont des entiers decimaux ; tout le reste est
/// ecarte pour qu'une entree de catalogue ne puisse pas sortir du dossier.
fn safe_app_id(app_id: &str) -> String {
    let cleaned: String = app_id.chars().filter(|c| c.is_ascii_digit()).collect();
    if cleaned.is_empty() {
        "0".to_string()
    } else {
        cleaned
    }
}

/// Racine des faux jeux : `<dossier de l'executable>/games/<app_id>/`.
fn game_root(app_id: &str) -> std::path::PathBuf {
    let exe_path: std::path::PathBuf = env::current_exe().unwrap_or_default();
    let exe_dir = exe_path.parent().unwrap_or_else(|| Path::new("")).to_path_buf();
    exe_dir.join("games").join(safe_app_id(app_id))
}

/// Rend un segment de chemin utilisable comme nom de dossier ou de fichier.
///
/// L'interface nettoie deja les noms fournis par Discord (certains portent un
/// prefixe `>`), mais la commande reste appelable avec n'importe quelle entree :
/// on refait le menage ici pour ne jamais construire de chemin invalide.
fn sanitize_segment(segment: &str) -> String {
    segment
        .chars()
        .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') && !c.is_control())
        .collect::<String>()
        .trim()
        .trim_end_matches(['.', ' '])
        .to_string()
}

/// Decoupe un chemin relatif en segments surs.
///
/// Les separateurs des deux styles sont acceptes ; les segments vides, `.`,
/// `..` et les prefixes absolus sont ecartes pour que le resultat reste
/// confine sous la racine du jeu.
fn safe_segments(path: &str) -> Vec<String> {
    path.split(['/', '\\'])
        .map(sanitize_segment)
        .filter(|segment| !segment.is_empty() && segment != "." && segment != "..")
        .collect()
}

/// Dossier contenant le faux executable, en tenant compte du sous-chemin
/// fourni par la liste Discord (par exemple `foundation/foundation.exe`).
fn game_folder(app_id: &str, path: &str) -> std::path::PathBuf {
    let mut folder = game_root(app_id);
    for segment in safe_segments(path) {
        folder.push(segment);
    }
    folder
}

/// Chemin complet du faux executable.
///
/// `create_fake_game` et `run_background_process` passent tous deux par ici :
/// le fichier cree et le fichier lance ne peuvent pas diverger.
fn game_executable_path(
    app_id: &str,
    path: &str,
    executable_name: &str,
) -> Result<std::path::PathBuf, String> {
    let mut full = game_folder(app_id, path);
    let segments = safe_segments(executable_name);
    if segments.is_empty() {
        return Err(format!("nom d'executable inexploitable : {:?}", executable_name));
    }
    for segment in segments {
        full.push(segment);
    }
    Ok(full)
}

/// Fichiers d'illustration telecharges pour un jeu (facultatifs).
fn game_banner_path(app_id: &str) -> std::path::PathBuf {
    game_root(app_id).join("banner.png")
}

fn game_icon_path(app_id: &str) -> std::path::PathBuf {
    game_root(app_id).join("icon.png")
}

/// Telecharge un PNG du CDN Discord vers `destination`.
///
/// Retourne `false` en cas d'echec : l'illustration est purement decorative,
/// la fenetre de simulation sait s'afficher sans elle.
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

/// Recupere la banniere (`cover_image_hash`) et l'icone (`icon_hash`) du jeu.
///
/// Si la banniere manque, l'icone lui sert de repli pour l'en-tete.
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

/// Localise le modele d'executable a copier.
///
/// En production il est livre comme ressource Tauri (`data/src-win.exe`) ;
/// les deux autres emplacements couvrent les builds locaux et le mode dev.
fn resolve_template_executable(handle: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    let exe_path: std::path::PathBuf = env::current_exe().unwrap_or_default();
    let exe_dir = exe_path.parent().unwrap_or_else(|| Path::new("")).to_path_buf();

    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(resource) = handle.path().resolve("data/src-win.exe", BaseDirectory::Resource) {
        candidates.push(resource);
    }
    candidates.push(exe_dir.join("data").join("src-win.exe"));
    candidates.push(exe_dir.join("template.exe"));

    if let Some(found) = candidates.iter().find(|p| p.is_file()) {
        return Ok(found.clone());
    }

    Err(format!(
        "modele introuvable (emplacements testes : {})",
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

    // Le nom transmis par Discord contient souvent un sous-dossier
    // (`foundation/foundation.exe`) : on cree l'arborescence du fichier cible et
    // non seulement celle du dossier de base.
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

    // Illustration facultative : son absence ne doit pas empecher le lancement.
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
            "Failed to start process: introuvable {}",
            executable_path.display()
        ));
    }

    let mut command = std::process::Command::new(&executable_path);
    command.args(["--title", name]);

    let banner_path = game_banner_path(&app_id);
    if banner_path.is_file() {
        command.arg("--image").arg(&banner_path);
    }

    let icon_path = game_icon_path(&app_id);
    if icon_path.is_file() {
        command.arg("--icon").arg(&icon_path);
    }

    match command
        .current_dir(&working_dir) // Set working directory to the game folder
        .spawn()
    {
        Ok(_) => Ok("Process started successfully".to_string()),
        Err(e) => Err(format!("Failed to start process: {}", e)),
    }
}

#[tauri::command(rename_all = "snake_case")]
async fn stop_process(exec_name: String) -> Result<(), String> {
    // Stop the process using taskkill command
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

/// Usage: Calling from JS:
/// ```javascript
/// await invoke('connect_to_discord_rpc_3', json, 'connect' | 'disconnect');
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
        // Take the client out, leaving None in its place
        client_guard.take()
        // MutexGuard is dropped here at the end of scope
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
                    // Take the client out, leaving None in its place
                    client_guard.take()
                    // MutexGuard is dropped here at the end of scope
                };
                if let Some(client) = client_option {
                    client.discord.disconnect().await;
                    println!("Disconnected from Discord RPC inner");
                }
            });
            // disconnect_task.abort();
        });
    });

    app.listen(event_disconnect, move |_| {
        println!("Disconnecting from Discord RPC...");
        task.abort();
    });
}

/// Miroir GitHub Pages de la liste des jeux detectables par Discord.
///
/// Ce miroir est une source de donnees, pas un lien de marque : il pointe vers
/// le depot d'origine, seul miroir publie a ce jour. Pour heberger le votre,
/// activez le workflow `.github/workflows/pages.yaml` sur votre depot puis
/// remplacez l'URL ci-dessous par `https://<utilisateur>.github.io/<depot>/detectable.json`
/// (et pensez a autoriser le domaine dans `src-tauri/capabilities/default.json`).
const GAMELIST_MIRROR_URL: &str =
    "https://markterence.github.io/discord-quest-completer/detectable.json";

/// URL officielle de l'API Discord listant les applications detectables.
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

    /// Chemin relatif a la racine du jeu, en `/`, pour comparer sans dependre
    /// du dossier d'installation.
    fn relative(app_id: &str, path: &str, executable_name: &str) -> String {
        let full = game_executable_path(app_id, path, executable_name).expect("chemin valide");
        full.strip_prefix(game_root(app_id))
            .expect("sous la racine du jeu")
            .to_string_lossy()
            .replace('\\', "/")
    }

    #[test]
    fn garde_le_sous_dossier_de_la_liste_discord() {
        // Forme majoritaire du catalogue : `dossier/jeu.exe`.
        assert_eq!(
            relative("1", "foundation", "foundation.exe"),
            "foundation/foundation.exe"
        );
    }

    #[test]
    fn accepte_un_executable_a_la_racine() {
        assert_eq!(relative("1", "", "minecraft.windows.exe"), "minecraft.windows.exe");
    }

    #[test]
    fn accepte_les_arborescences_profondes() {
        assert_eq!(
            relative("1", "minecraft/runtime/jre-x64/1.8.0_25/bin", "javaw.exe"),
            "minecraft/runtime/jre-x64/1.8.0_25/bin/javaw.exe"
        );
    }

    #[test]
    fn nettoie_le_prefixe_discord() {
        // `>hl2.exe` marque un processus a observer via son parent ; le caractere
        // est interdit dans un nom de fichier Windows.
        assert_eq!(relative("1", "", ">hl2.exe"), "hl2.exe");
    }

    #[test]
    fn preserve_les_noms_non_latins() {
        assert_eq!(
            relative("1", "\u{6d41}\u{4ea1}\u{9ed1}\u{9053}", "pathofexilesteam.exe"),
            "\u{6d41}\u{4ea1}\u{9ed1}\u{9053}/pathofexilesteam.exe"
        );
    }

    #[test]
    fn confine_les_chemins_hors_racine() {
        // La liste Discord ne contient aucun chemin absolu, mais la commande est
        // appelable avec n'importe quelle entree : rien ne doit pouvoir sortir de
        // `games/<app_id>/`.
        assert_eq!(relative("1", "../../windows", "cmd.exe"), "windows/cmd.exe");
        // Le prefixe de lecteur perd son `:` et redevient un simple dossier.
        assert_eq!(
            relative("1", "C:/Windows/System32", "cmd.exe"),
            "C/Windows/System32/cmd.exe"
        );

        for path in ["../../windows", "C:/Windows/System32", "..", "/", "\\\\serveur\\partage"] {
            let full = game_executable_path("1", path, "cmd.exe").unwrap();
            assert!(
                full.starts_with(game_root("1")),
                "{} sort de la racine du jeu",
                full.display()
            );
        }
    }

    #[test]
    fn rejette_un_nom_vide() {
        assert!(game_executable_path("1", "jeu", "").is_err());
        assert!(game_executable_path("1", "jeu", "??").is_err());
    }

    #[test]
    fn conserve_l_identifiant_complet() {
        // Les identifiants Discord depassent 2^53 : passes en nombre depuis le
        // frontend ils seraient arrondis (99 % du catalogue), ce qui casserait
        // le dossier du jeu et l'URL du CDN de la banniere.
        let id = "446061700496621578";
        assert!(
            game_root(id).ends_with(id),
            "racine attendue sur {id}, obtenue {:?}",
            game_root(id)
        );
    }

    #[test]
    fn ecarte_un_identifiant_non_numerique() {
        // L'app_id sert de nom de dossier : rien ne doit pouvoir en sortir.
        assert_eq!(safe_app_id("../../evil"), "0");
        assert_eq!(safe_app_id("446061700496621578"), "446061700496621578");
        assert_eq!(safe_app_id("44a6/0b6"), "44606");
        // Un identifiant vide ou purement textuel retombe sur un dossier neutre.
        assert!(game_root("../../Windows").ends_with("0"));
    }

    #[test]
    fn creation_et_lancement_visent_le_meme_fichier() {
        // `create_fake_game` copie le modele ici, `run_background_process` le
        // lance : les deux commandes doivent calculer un chemin identique.
        let created = game_executable_path("42", "win64", "gmod.exe").unwrap();
        let launched = game_executable_path("42", "win64", "gmod.exe").unwrap();
        assert_eq!(created, launched);
        assert_eq!(launched.parent().unwrap(), game_folder("42", "win64"));
    }
}
