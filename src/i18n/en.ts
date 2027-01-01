/**
 * English texts. This file is the reference: `fr.ts` must contain exactly the
 * same keys, otherwise the project does not compile.
 *
 * A text that includes a value (a number, a game name…) is written as a function.
 */

/** "1 game", "2 games". */
const games = (n: number) => `${n} ${n === 1 ? 'game' : 'games'}`;

export const en = {
    nav: {
        home: 'Home',
        rotation: 'Rotation',
        log: 'Log',
    },

    layout: {
        language: 'Language',
        appearance: (mode: string) => `Appearance: ${mode} (click to change)`,
        changeAppearance: 'Change appearance',
        openGitHub: 'Open GitHub',
        disclaimer: 'Open source, for educational purposes. Not allowed by Discord\'s Terms of Service: use at your own risk.',
    },

    theme: {
        system: 'System',
        light: 'Light',
        dark: 'Dark',
    },

    search: {
        placeholder: 'Search for a game verified by Discord…',
        refresh: 'Refresh',
        refreshHint: 'Download the latest list of games',
        added: 'Added',
        add: 'Add',
        noResult: (query: string) => `No game matches “${query}”.`,
        empty: 'Type the name of a game to add it to your list.',
    },

    home: {
        updatingCatalogue: 'Updating the list of games…',
        gamesAvailable: (n: string) => `${n} verified games available`,
        myList: 'My list',
        emptyList: 'Your list is empty.',
        emptyListHint: 'Add a game from the search bar.',
        running: 'Running',
        stopped: 'Stopped',
        removeFromList: 'Remove from the list',
        executables: 'Executables detected by Discord',
        otherNames: 'Other names',
        advanced: 'Advanced options',
        autoStop: 'Stop automatically after',
        autoStopMinutes: 'Minutes before the automatic stop',
        minutes: 'minutes',
        autoStopHint: (max: number) => `Most quests ask for 15 minutes. If Discord is late counting, add one or two. ${max} minutes at most.`,
        noGameSelected: 'No game selected',
        noGameSelectedHint: 'Three steps are all it takes.',
        steps: [
            'Search for a game verified by Discord and add it to your list.',
            'Select it in the left column.',
            'Start an executable, then leave it running for as long as the quest requires.',
        ],
        // The game name is displayed in bold between these two parts.
        statusBefore: 'Discord should show',
        statusAfter: 'on your profile.',
        statusIdle: 'Nothing is running. Check your Discord profile after starting a game.',
    },

    executables: {
        none: 'This game has no Windows executable.',
        start: 'Start',
        stop: 'Stop',
        timeLeft: 'Time left before the automatic stop',
    },

    richPresence: {
        title: 'Discord Rich Presence',
        hint: 'Shows the game on your profile without starting a process. Experimental: it does not complete quests.',
        button: {
            disconnected: 'Connect Rich Presence',
            connecting: 'Connecting to Discord…',
            connected: 'Disconnect from Discord',
        },
        connectedFor: (name: string) => `Connected. Your profile shows: ${name}`,
        discordClosed: 'Discord is not open. Open the Discord application, then try again.',
        discordSilent: 'Discord does not answer. Restart it, then try again.',
        failed: (reason: string) => `The connection to Discord failed: ${reason}`,
        lost: 'The connection was lost: Discord was closed or restarted.',
    },

    dialogs: {
        experimentalTitle: 'Experimental feature',
        experimentalBody: 'This option sends Discord an activity with the identifier of a real game, instead of letting Discord detect a process that is actually running.',
        experimentalRisk: 'Discord may treat this as “self-botting” and flag your account. It does not complete quests either.',
        cancel: 'Cancel',
        continueAnyway: 'Continue anyway',
    },

    rotation: {
        title: 'Automatic rotation',
        intro: 'Runs several games one after the other, each for a random time between your two limits. Only one game runs at a time.',
        settings: 'Settings',
        inMyList: (n: number) => `${n} in my list`,
        whichGames: 'Which games?',
        sources: {
            list: 'My list',
            'list-then-random': 'My list, then random',
            random: 'Random from the catalogue',
        },
        sourceHints: {
            list: 'Runs the games in your list. If you ask for more games than it contains, the list starts over.',
            'list-then-random': 'Starts with your list, then adds verified games picked at random.',
            random: 'Ignores your list and picks verified games at random from the whole Discord catalogue.',
        },
        timesAndCount: 'Times and number of games',
        min: 'Min. (min)',
        max: 'Max. (min)',
        count: 'Games',
        limits: (minutes: number, count: number) => `Limits: ${minutes} min per game, ${count} games.`,
        summaryFixed: (count: number, minutes: number, total: string) =>
            `${games(count)} × ${minutes} min, ${total} in total.`,
        summaryRange: (count: number, low: number, high: number, shortest: string, longest: string) =>
            `${games(count)} × ${low} to ${high} min, between ${shortest} and ${longest} in total.`,
        start: 'Start the rotation',
        stop: 'Stop',
        skip: 'Skip',
        skipHint: 'Go to the next game',
        position: (current: number, total: number) => `Game ${current} of ${total}`,
        stepDuration: 'Time for this game:',
        cycleRemaining: 'Left in the rotation:',
        next: 'Next:',
        windowHint: 'A simulation window opens for each game and closes by itself when its time is up.',
        queue: 'Queue',
        clear: 'Clear',
        noQueue: 'No rotation running.',
        noQueueHint: 'Set the times on the left, then start: the queue will appear here.',
        plannedTotal: (total: string) => `Planned total: ${total}.`,
        status: {
            pending: 'Waiting',
            running: 'Running',
            done: 'Done',
            failed: 'Failed',
            skipped: 'Skipped',
        },
        errors: {
            notWholeNumbers: 'The times and the number of games must be whole numbers.',
            minTooLow: (min: number) => `The minimum time must be at least ${min} min.`,
            maxBelowMin: 'The maximum time cannot be shorter than the minimum time.',
            maxTooHigh: (max: number) => `The maximum time cannot exceed ${max} min.`,
            countOutOfRange: (min: number, max: number) => `The number of games must be between ${min} and ${max}.`,
            emptyList: 'Your list is empty: add a game from the Home page or choose another source.',
            noUsableGame: 'No usable game was found for this source.',
        },
    },

    log: {
        title: 'Activity log',
        intro: 'History of what the application did. Useful to understand a problem or to add details to a bug report.',
        filters: {
            all: 'All',
            info: 'Info',
            warning: 'Warnings',
            error: 'Errors',
            debug: 'Debug',
        },
        types: {
            info: 'INFO',
            error: 'ERROR',
            warning: 'WARNING',
            debug: 'DEBUG',
        },
        copy: 'Copy',
        copied: 'Copied!',
        clear: 'Clear',
        empty: 'Nothing to show.',
    },

    /** Lines written in the activity log. */
    events: {
        fetchingMirror: 'Downloading the list of games from the GitHub mirror…',
        fetchingDiscord: 'Downloading the list of games from Discord…',
        loadingBundled: 'Loading the list of games shipped with the application…',
        mirrorFailed: (reason: string) => `The GitHub mirror could not be reached: ${reason}`,
        discordFailed: (reason: string) => `Discord could not be reached: ${reason}`,
        bundledFailed: 'The list shipped with the application could not be loaded.',
        usingMirror: (n: number) => `Using the list from the GitHub mirror (${n} entries).`,
        usingDiscord: (n: number) => `Using the list from Discord (${n} entries).`,
        usingBundled: (n: number) => `Using the list shipped with the application (${n} entries).`,
        gameAdded: (name: string) => `Game added to the list: ${name}`,
        gameCreated: (name: string) => `Simulation file created for: ${name}`,
        createFailedWith: (reason: string) => `The simulation file could not be created: ${reason}`,
        starting: (name: string, executable: string) => `Starting: ${name} (${executable})`,
        willStop: (name: string, minutes: number) => `${name} will stop by itself after ${minutes} min.`,
        timeUp: (name: string) => `Time is up: ${name} has stopped.`,
        windowClosed: (name: string) => `The simulation window was closed: ${name}`,
        stillRunning: (name: string) => `Already running: ${name}`,
        startFailed: (reason: string) => `The game could not be started: ${reason}`,
        stopped: (name: string, executable: string) => `Stopped: ${name} (${executable})`,
        stopFailed: (reason: string) => `The game could not be stopped: ${reason}`,
        rpcConnecting: (name: string) => `Connecting to Discord for: ${name}`,
        rpcConnected: (name: string) => `Connected to Discord for: ${name}`,
        rpcDisconnected: 'Disconnected from Discord.',
        rotationImpossible: (reason: string) => `The rotation cannot start: ${reason}`,
        rotationShorter: (found: number, wanted: number) => `Rotation: only ${found} of the ${wanted} requested games can be used.`,
        rotationStarted: (count: number, total: string) => `Rotation started: ${games(count)}, ${total} in total.`,
        rotationGameStarted: (position: string, name: string, duration: string) => `Rotation ${position}: ${name} started for ${duration}.`,
        rotationGameFailed: (position: string, name: string, reason: string) => `Rotation ${position}: ${name} could not be started: ${reason}`,
        rotationStopFailed: (position: string, name: string, reason: string) => `Rotation ${position}: ${name} could not be stopped: ${reason}`,
        rotationGameSkipped: (position: string, name: string) => `Rotation ${position}: ${name} skipped.`,
        rotationInterrupted: (count: number) => `Rotation stopped after ${games(count)}.`,
        rotationFinished: (count: number) => `Rotation finished: ${games(count)} played.`,
    },

    /** Message box shown when the list of games cannot be updated. */
    updateAlert: {
        title: 'Updating the list of games',
        body: 'The latest list could not be downloaded. Check your internet connection.\n\nYou can still use the list shipped with the application.',
    },
};

export type Messages = typeof en;
