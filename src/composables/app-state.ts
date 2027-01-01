import { createGlobalState } from '@vueuse/core'
import { computed, ComputedRef, ShallowRef, shallowRef, triggerRef } from 'vue'

export const Pages = {
    HOME: 'home',
    ROTATION: 'rotation',
    LOG: 'log',
} as const
export type Pages = typeof Pages[keyof typeof Pages]

export type LogType = 'info' | 'error' | 'warning' | 'debug'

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

/** Number of lines kept in the activity log; the oldest ones are dropped. */
const MAX_LOGS = 500

/** Current page and activity log, shared by the whole application. */
export const useGlobalState = createGlobalState(
  () => {
    const page = shallowRef<Pages>(Pages.HOME)

    const logs = shallowRef<AppLogObject[]>([])

    const count = shallowRef(0)

    const doubleCount = computed(() => count.value * 2)

    function increment() {
      count.value++
    }

    function setPage(newPage: Pages) {
      page.value = newPage
    }

    /** `addLog('message')` writes an info line, `addLog('error', 'message')` an error. */
    function addLog(type: string | LogType, newLog?: string) {
      if (!newLog) {
        newLog = type;
        type = 'info';
      }

      logs.value.push({ type: type as LogType, message: `${newLog}`, timestamp: new Date() });

      if (logs.value.length > MAX_LOGS) {
        logs.value.splice(0, logs.value.length - MAX_LOGS);
      }

      // Vue does not watch the content of the array: it has to be told to refresh.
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
