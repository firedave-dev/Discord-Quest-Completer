import { createGlobalState } from '@vueuse/core';
import { computed, ref, shallowRef } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Game } from '@/types/types';
import { useI18n } from '@/i18n';
import { useGlobalState } from './app-state';
import { formatError } from './game-runner';

/** Codes returned by the Rust side (`src-tauri/src/rpc.rs`). */
const DISCORD_CLOSED = 'discord-closed';
const DISCORD_SILENT = 'discord-silent';

/**
 * Rich Presence: shows a game on the Discord profile without starting a process.
 *
 * The status only becomes `connected` once Discord has accepted the game, and goes
 * back to `disconnected` if Discord is closed.
 */
export const useRichPresence = createGlobalState(() => {
    const { addLog } = useGlobalState();
    const { t } = useI18n();

    const status = ref<'disconnected' | 'connecting' | 'connected'>('disconnected');
    const game = shallowRef<Game | null>(null);

    // The problem is stored as a function so that it follows a change of language.
    const problem = shallowRef<(() => string) | null>(null);
    const error = computed(() => problem.value?.() ?? null);

    function fail(text: () => string) {
        status.value = 'disconnected';
        game.value = null;
        problem.value = text;
        addLog('error', text());
    }

    // Sent by the Rust side when the connection is lost.
    listen('rich-presence-lost', () => fail(() => t.value.richPresence.lost));

    async function connect(wanted: Game) {
        if (status.value !== 'disconnected') return;

        status.value = 'connecting';
        game.value = wanted;
        problem.value = null;
        addLog(t.value.events.rpcConnecting(wanted.name));

        try {
            await invoke('connect_rich_presence', {
                activity_json: JSON.stringify({ app_id: wanted.id }),
            });
            status.value = 'connected';
            addLog(t.value.events.rpcConnected(wanted.name));
        } catch (reason) {
            const code = formatError(reason);
            fail(() => {
                if (code === DISCORD_CLOSED) return t.value.richPresence.discordClosed;
                if (code === DISCORD_SILENT) return t.value.richPresence.discordSilent;
                return t.value.richPresence.failed(code);
            });
        }
    }

    async function disconnect() {
        if (status.value !== 'connected') return;
        status.value = 'disconnected';
        game.value = null;
        await invoke('disconnect_rich_presence');
        addLog(t.value.events.rpcDisconnected);
    }

    return { status, game, error, connect, disconnect };
});
