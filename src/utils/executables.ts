import { path } from '@tauri-apps/api';
import { EXECUTABLE_OS } from '@/constants/constants';
import type { Game, GameExecutable } from '@/types/types';

/** Discord separates folders with `/` (`foundation/foundation.exe`), sometimes with `\`. */
const PATH_SEPARATORS = /[\\/]/;

/**
 * Characters that Windows does not allow in a file name.
 *
 * Discord puts a `>` in front of some executables (`>hl2.exe`, `>javaw.exe`).
 * The character is removed rather than the whole entry: otherwise Minecraft,
 * Half-Life 2 or Garry's Mod could not be started.
 */
const ILLEGAL_CHARACTERS = /[<>:"|?*\x00-\x1f]/g;

/** Turns one part of a path into a valid folder or file name. */
function sanitizeSegment(segment: string) {
    // Windows does not allow a name to end with a space or a dot either.
    return segment.replace(ILLEGAL_CHARACTERS, '').trim().replace(/[ .]+$/, '');
}

/** Splits `folder/game.exe` into `['folder', 'game.exe']`. */
export function toSegments(executable: GameExecutable) {
    return executable.name.split(PATH_SEPARATORS).map(sanitizeSegment).filter(Boolean);
}

/** Same as `toSegments`, without the file extension, for display. */
export function splitExecutableName(executable: GameExecutable) {
    const allSections = toSegments(executable);

    const last = allSections[allSections.length - 1];
    const name = last?.split('.').slice(0, -1).join('.') || last;
    return [
        ...allSections.slice(0, -1),
        name,
    ];
}

/** Folder of the simulation file, inside `games/<app_id>/`. */
export function getExecutablePath(executable: GameExecutable) {
    return toSegments(executable).slice(0, -1).join(path.sep());
}

/** Name of the simulation file. Discord recognises the game by this name. */
export function getFilename(executable: GameExecutable) {
    return toSegments(executable).pop();
}

/** Tells whether an executable can be simulated. Only Windows is supported. */
export function isSupportedExecutable(executable: GameExecutable) {
    if (executable.os === EXECUTABLE_OS.LINUX || executable.os === EXECUTABLE_OS.DARWIN) {
        return false;
    }
    return toSegments(executable).length > 0;
}

/** Executables of a game that can be simulated. */
export function supportedExecutables(game: Game) {
    return game.executables?.filter(isSupportedExecutable) ?? [];
}

/** Adds the information the Rust side needs to create and start the file. */
export function toPayloadExecutable(executable: GameExecutable): GameExecutable {
    return {
        ...executable,
        path: getExecutablePath(executable),
        segments: toSegments(executable).length,
        filename: getFilename(executable),
    };
}

/**
 * Executable used by the rotation, which does not ask the user to choose.
 *
 * The game itself is preferred to its launcher, which Discord detects less reliably.
 */
export function pickDefaultExecutable(game: Game): GameExecutable | null {
    const candidates = supportedExecutables(game);
    if (candidates.length === 0) return null;
    return candidates.find(executable => !executable.is_launcher) ?? candidates[0];
}
