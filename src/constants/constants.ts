import { InjectionKey } from "vue";

export const EXECUTABLE_OS = {
    WINDOWS: 'win32',
    DARWIN: 'darwin',
    LINUX: 'linux',
    ANDROID: 'android',
    IOS: 'ios',
} as const;

/** Name of the application and external links. */
export const APP = {
    name: 'Discord Quest Completer',
    tagline: 'Complete Discord quests without installing the games',
    author: 'firedave-dev',
    githubUrl: 'https://github.com/firedave-dev',
    repositoryUrl: 'https://github.com/firedave-dev/Discord-Quest-Completer',
} as const;

/** Names of the operating systems, as shown on screen. */
export const OS_LABELS: Record<string, string> = {
    [EXECUTABLE_OS.WINDOWS]: 'Windows',
    [EXECUTABLE_OS.DARWIN]: 'macOS',
    [EXECUTABLE_OS.LINUX]: 'Linux',
    [EXECUTABLE_OS.ANDROID]: 'Android',
    [EXECUTABLE_OS.IOS]: 'iOS',
};

export const GameActionsKey = Symbol() as InjectionKey<string>;
