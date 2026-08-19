import { createGlobalState, useStorage } from '@vueuse/core'
import { watchEffect } from 'vue'

export const ThemeMode = {
    SYSTEM: 'system',
    LIGHT: 'light',
    DARK: 'dark',
} as const
export type ThemeMode = typeof ThemeMode[keyof typeof ThemeMode]

export const THEME_LABELS: Record<ThemeMode, string> = {
    system: 'Système',
    light: 'Clair',
    dark: 'Sombre',
}

/**
 * Gère l'apparence de l'application (clair / sombre / système).
 * Le mode choisi est écrit sur `<html data-theme="...">` et retenu entre
 * deux lancements ; en mode « système » l'attribut est retiré et c'est la
 * préférence du système d'exploitation qui s'applique.
 */
export const useTheme = createGlobalState(() => {
    const mode = useStorage<ThemeMode>('dqc:theme', ThemeMode.SYSTEM)

    watchEffect(() => {
        const root = document.documentElement
        if (mode.value === ThemeMode.SYSTEM) {
            root.removeAttribute('data-theme')
        } else {
            root.setAttribute('data-theme', mode.value)
        }
    })

    /** Fait défiler les modes : Système → Clair → Sombre → Système. */
    function cycleTheme() {
        mode.value =
            mode.value === ThemeMode.SYSTEM ? ThemeMode.LIGHT
            : mode.value === ThemeMode.LIGHT ? ThemeMode.DARK
            : ThemeMode.SYSTEM
    }

    return { mode, cycleTheme }
})
