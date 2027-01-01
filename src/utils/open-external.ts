import { openUrl } from '@tauri-apps/plugin-opener'

/**
 * Opens a link in the default browser.
 *
 * `window.open` is used when the interface runs in a browser during development,
 * where the Tauri plugin is not available.
 */
export async function openExternal(url: string) {
    try {
        await openUrl(url)
    } catch (error) {
        console.error('The link could not be opened:', error)
        window.open(url, '_blank', 'noopener,noreferrer')
    }
}
