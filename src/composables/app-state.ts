import { createGlobalState } from '@vueuse/core'
import { computed, ComputedRef, ShallowRef, shallowRef, triggerRef } from 'vue'

export const Pages = {
    HOME: 'home',
    ROTATION: 'rotation',
    JOURNAL: 'journal',
} as const
export type Pages = typeof Pages[keyof typeof Pages]

export type LogType = 'info' | 'error' | 'warning' | 'debug'

/** Libellés français affichés dans le journal. */
export const LOG_LABELS: Record<LogType, string> = {
    info: 'INFO',
    error: 'ERREUR',
    warning: 'AVERTISSEMENT',
    debug: 'DÉBOGAGE',
}

export interface AppLogObject {
    type: LogType;
    message: string;
    timestamp: Date;
}

export interface UseGlobalStateReturn {
    page: ShallowRef<Pages>,
    count: ShallowRef<number>,
    doubleCount: ComputedRef<number>,
    setPage: (newPage: Pages) => void,
    increment: () => void,
    logs: ShallowRef<AppLogObject[]>,
    addLog: {
        (type: LogType, newLog: string): void;
        (newLog: string): void;
    };
    clearLogs: () => void,
}

/** Nombre maximum d'entrées conservées dans le journal. */
const MAX_LOGS = 500

export const useGlobalState = createGlobalState(
  () => {
    // état
    const page = shallowRef<Pages>(Pages.HOME)

    const logs = shallowRef<AppLogObject[]>([])

    const count = shallowRef(0)

    // valeurs dérivées
    const doubleCount = computed(() => count.value * 2)

    // actions
    function increment() {
      count.value++
    }

    function setPage(newPage: Pages) {
      page.value = newPage
    }

    function addLog(type: string | LogType, newLog?: string) {
      if (!newLog) {
        newLog = type;
        type = 'info';
      }

      logs.value.push({ type: type as LogType, message: `${newLog}`, timestamp: new Date() });

      // On borne le journal pour éviter une croissance infinie en session longue.
      if (logs.value.length > MAX_LOGS) {
        logs.value.splice(0, logs.value.length - MAX_LOGS);
      }

      // `logs` est une shallowRef : la mutation du tableau doit être signalée.
      triggerRef(logs);
    }

    function clearLogs() {
      logs.value = []
    }

    return {
        page,
        count,
        doubleCount,
        setPage,
        increment,
        logs,
        addLog,
        clearLogs
    } as UseGlobalStateReturn
  }
)
