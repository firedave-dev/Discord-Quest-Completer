import { createGlobalState, useStorage } from '@vueuse/core';
import { computed, watchEffect } from 'vue';
import { en, type Messages } from './en';
import { fr } from './fr';

/**
 * Languages offered in the header.
 *
 * To add one: create its file next to `fr.ts`, then declare it here and in
 * `LANGUAGES`. The simulation window has its own short list of texts in
 * `src-win/src/texts.rs`.
 */
const MESSAGES = { en, fr } satisfies Record<string, Messages>;

export type Language = keyof typeof MESSAGES;

export const LANGUAGES: { code: Language; name: string }[] = [
    { code: 'en', name: 'English' },
    { code: 'fr', name: 'Français' },
];

/** Format used to write numbers and times in each language. */
const LOCALES: Record<Language, string> = {
    en: 'en-US',
    fr: 'fr-FR',
};

const DEFAULT_LANGUAGE: Language = 'en';

/**
 * Current language and its texts.
 *
 * In a template: `{{ t.home.myList }}`. In a script: `t.value.home.myList`.
 * The choice is remembered between two launches.
 */
export const useI18n = createGlobalState(() => {
    const stored = useStorage<Language>('dqc:language', DEFAULT_LANGUAGE);

    // The stored value may be unknown if it was edited by hand or written by
    // another version of the application.
    const language = computed<Language>({
        get: () => (LANGUAGES.some(({ code }) => code === stored.value) ? stored.value : DEFAULT_LANGUAGE),
        set: value => { stored.value = value; },
    });

    const t = computed<Messages>(() => MESSAGES[language.value]);
    const locale = computed(() => LOCALES[language.value]);

    // Screen readers rely on this attribute to pick the right pronunciation.
    watchEffect(() => { document.documentElement.lang = language.value; });

    return { language, t, locale };
});
