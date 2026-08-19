import { InjectionKey } from "vue";

export const EXECUTABLE_OS = {
    WINDOWS: 'win32',
    DARWIN: 'darwin',
    LINUX: 'linux',
    ANDROID: 'android',
    IOS: 'ios',
} as const;

/**
 * Identité de l'application et liens externes.
 * Centralisé ici pour n'avoir qu'un seul endroit à modifier.
 */
export const APP = {
    name: 'Discord Quest Completer',
    tagline: 'Terminez vos quêtes Discord sans installer les jeux',
    author: 'firedave-dev',
    githubUrl: 'https://github.com/firedave-dev',
    repositoryUrl: 'https://github.com/firedave-dev/discord-quest-completer',
} as const;

/** Libellés lisibles des systèmes d'exploitation. */
export const OS_LABELS: Record<string, string> = {
    [EXECUTABLE_OS.WINDOWS]: 'Windows',
    [EXECUTABLE_OS.DARWIN]: 'macOS',
    [EXECUTABLE_OS.LINUX]: 'Linux',
    [EXECUTABLE_OS.ANDROID]: 'Android',
    [EXECUTABLE_OS.IOS]: 'iOS',
};

export const GameActionsKey = Symbol() as InjectionKey<string>;
