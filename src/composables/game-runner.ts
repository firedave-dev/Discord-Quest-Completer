import { invoke } from '@tauri-apps/api/core';
import type { Game, GameExecutable } from '@/types/types';

/**
 * Ponts vers les commandes Rust qui manipulent les faux jeux.
 *
 * L'accueil et la rotation automatique passent tous les deux par ici : la forme
 * des charges utiles ne peut donc pas diverger entre les deux écrans.
 *
 * `executable` doit avoir été préparé par `toPayloadExecutable`.
 */

/** Crée le faux exécutable et met en cache l'illustration du jeu. */
export function createFakeGame(game: Game, executable: GameExecutable) {
    return invoke('create_fake_game', {
        path: executable.path,
        executable_name: executable.filename,
        path_len: executable.segments,
        // L'identifiant reste une chaine : les flocons Discord depassent
        // Number.MAX_SAFE_INTEGER et `Number()` les arrondit (99 % du catalogue),
        // ce qui casse le dossier du jeu et l'URL du CDN.
        app_id: game.id,
        icon_hash: game.icon_hash ?? null,
        cover_image_hash: game.cover_image_hash ?? null,
    });
}

/** Lance le faux exécutable ; Discord voit alors le jeu comme démarré. */
export function startFakeGame(game: Game, executable: GameExecutable) {
    return invoke('run_background_process', {
        name: game.name,
        path: executable.path,
        executable_name: executable.filename,
        path_len: executable.segments,
        app_id: game.id,
    });
}

/** Termine le processus du faux jeu. */
export function stopFakeGame(executable: GameExecutable) {
    return invoke('stop_process', { exec_name: executable.filename! });
}

export function formatError(error: unknown) {
    return error instanceof Error ? error.message : String(error);
}
