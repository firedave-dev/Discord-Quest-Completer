import { invoke } from '@tauri-apps/api/core';
import type { Game, GameExecutable } from '@/types/types';
import { useI18n } from '@/i18n';

/*
 * Calls to the Rust side (`src-tauri/src/lib.rs`) that create, start and stop a
 * simulated game.
 *
 * `executable` must come from `toPayloadExecutable`.
 *
 * `app_id` is sent as text on purpose: Discord identifiers are too long for a
 * JavaScript number, which would silently change their last digits.
 */

/** Creates the simulation file and downloads the artwork of the game. */
export function createFakeGame(game: Game, executable: GameExecutable) {
    return invoke('create_fake_game', {
        path: executable.path,
        executable_name: executable.filename,
        path_len: executable.segments,
        app_id: game.id,
        icon_hash: game.icon_hash ?? null,
        cover_image_hash: game.cover_image_hash ?? null,
    });
}

/**
 * Opens the simulation window; Discord then sees the game as running.
 *
 * With `stopAfterSeconds`, the window closes by itself when the time is up.
 */
export function startFakeGame(game: Game, executable: GameExecutable, stopAfterSeconds?: number) {
    const { language } = useI18n();
    return invoke('run_background_process', {
        name: game.name,
        path: executable.path,
        executable_name: executable.filename,
        path_len: executable.segments,
        app_id: game.id,
        language: language.value,
        stop_after_seconds: stopAfterSeconds ?? null,
    });
}

/**
 * Closes the simulation window.
 *
 * Only the file created by this application is concerned: the real game stays open.
 */
export function stopFakeGame(game: Game, executable: GameExecutable) {
    return invoke('stop_process', {
        path: executable.path,
        executable_name: executable.filename,
        app_id: game.id,
    });
}

/** Simulations that are running, written `<game id>/<folder>/<file>`. */
export async function listRunningGames() {
    return (await invoke<string[] | null>('running_games')) ?? [];
}

export function formatError(error: unknown) {
    return error instanceof Error ? error.message : String(error);
}
