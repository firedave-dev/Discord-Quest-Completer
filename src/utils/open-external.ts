import { openUrl } from '@tauri-apps/plugin-opener'

/**
 * Ouvre un lien dans le navigateur par défaut du système.
 * Utilise le plugin Tauri « opener » et retombe sur `window.open`
 * lorsque l'interface est lancée hors de l'application de bureau.
 */
export async function openExternal(url: string) {
    try {
        await openUrl(url)
    } catch (error) {
        console.error('Impossible d’ouvrir le lien :', error)
        window.open(url, '_blank', 'noopener,noreferrer')
    }
}
