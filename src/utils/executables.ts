import { path } from '@tauri-apps/api';
import { EXECUTABLE_OS } from '@/constants/constants';
import type { Game, GameExecutable } from '@/types/types';

/**
 * Séparateurs de segments utilisés par la liste Discord : `foundation/foundation.exe`.
 * Certaines entrées utilisent l'antislash Windows, d'où la classe de caractères.
 */
const PATH_SEPARATORS = /[\\/]/;

/**
 * Caractères que Windows refuse dans un nom de fichier.
 *
 * Discord préfixe certains exécutables d'un `>` (`>hl2.exe`, `>javaw.exe`) pour
 * signaler qu'il faut aussi observer le processus parent. On nettoie le nom au
 * lieu d'écarter l'entrée : sinon Minecraft, Half-Life 2, Team Fortress 2 et
 * Garry's Mod n'auraient aucun exécutable proposé.
 */
const ILLEGAL_CHARACTERS = /[<>:"|?*\x00-\x1f]/g;

/** Rend un segment de chemin utilisable comme nom de dossier ou de fichier. */
function sanitizeSegment(segment: string) {
    // Windows rejette aussi les espaces et points en fin de segment.
    return segment.replace(ILLEGAL_CHARACTERS, '').trim().replace(/[ .]+$/, '');
}

/** Découpe le nom d'un exécutable en segments (dossiers + fichier final). */
export function toSegments(executable: GameExecutable) {
    return executable.name.split(PATH_SEPARATORS).map(sanitizeSegment).filter(Boolean);
}

/** Découpe le chemin de l'exécutable en segments lisibles (fil d'Ariane). */
export function splitExecutableName(executable: GameExecutable) {
    const allSections = toSegments(executable);

    const last = allSections[allSections.length - 1];
    // On retire l'extension ; s'il n'y en a pas, on garde le segment tel quel.
    const name = last?.split('.').slice(0, -1).join('.') || last;
    return [
        ...allSections.slice(0, -1),
        name,
    ];
}

/** Sous-dossier du faux jeu, relatif à `games/<app_id>/`. */
export function getExecutablePath(executable: GameExecutable) {
    return toSegments(executable).slice(0, -1).join(path.sep());
}

/** Nom de fichier que portera le faux exécutable, et donc le processus. */
export function getFilename(executable: GameExecutable) {
    return toSegments(executable).pop();
}

/**
 * Un exécutable est exploitable s'il vise Windows et s'il reste quelque chose
 * une fois les caractères interdits retirés.
 */
export function isSupportedExecutable(executable: GameExecutable) {
    // Linux et macOS ne sont pas encore pris en charge.
    if (executable.os === EXECUTABLE_OS.LINUX || executable.os === EXECUTABLE_OS.DARWIN) {
        return false;
    }
    return toSegments(executable).length > 0;
}

/** Exécutables Windows exploitables d'un jeu. */
export function supportedExecutables(game: Game) {
    return game.executables?.filter(isSupportedExecutable) ?? [];
}

/** Complète l'exécutable avec les informations attendues par le backend Rust. */
export function toPayloadExecutable(executable: GameExecutable): GameExecutable {
    return {
        ...executable,
        path: getExecutablePath(executable),
        segments: toSegments(executable).length,
        filename: getFilename(executable),
    };
}

/**
 * Exécutable retenu par défaut pour un jeu, utilisé par la rotation automatique.
 *
 * Les lanceurs sont évités quand une alternative existe : ils démarrent souvent
 * un second processus côté Discord, ce qui rend la détection moins fiable.
 */
export function pickDefaultExecutable(game: Game): GameExecutable | null {
    const candidates = supportedExecutables(game);
    if (candidates.length === 0) return null;
    return candidates.find(executable => !executable.is_launcher) ?? candidates[0];
}
