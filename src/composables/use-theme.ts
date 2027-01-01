import { createGlobalState, useStorage } from '@vueuse/core'
import { watchEffect } from 'vue'

export const ThemeMode = {
    SYSTEM: 'system',
    LIGHT: 'light',
    DARK: 'dark',
} as const
export type ThemeMode = typeof ThemeMode[keyof typeof ThemeMode]

/**
 * Appearance of the application: light, dark, or same as Windows.
 *
 * The choice is remembered between two launches. It is written on the page as
 * `<html data-theme="...">`; without this attribute, the stylesheet follows Windows.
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

    /** Switches to the next mode: system, light, dark, then system again. */
    function cycleTheme() {
        mode.value =
            mode.value === ThemeMode.SYSTEM ? ThemeMode.LIGHT
            : mode.value === ThemeMode.LIGHT ? ThemeMode.DARK
            : ThemeMode.SYSTEM
    }

    return { mode, cycleTheme }
})
