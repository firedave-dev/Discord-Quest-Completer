function split(ms: number) {
    const totalSeconds = Math.max(0, Math.round(ms / 1000));
    return {
        hours: Math.floor(totalSeconds / 3600),
        minutes: Math.floor((totalSeconds % 3600) / 60),
        seconds: totalSeconds % 60,
    };
}

const twoDigits = (value: number) => String(value).padStart(2, '0');

/** Time in words: `1 h 05 min`, `7 min 30 s`, `2 min` or `45 s`. */
export function formatDuration(ms: number) {
    const { hours, minutes, seconds } = split(ms);

    if (hours > 0) return `${hours} h ${twoDigits(minutes)} min`;
    if (minutes === 0) return `${seconds} s`;
    return seconds === 0 ? `${minutes} min` : `${minutes} min ${twoDigits(seconds)} s`;
}

/** Countdown: `MM:SS` or `H:MM:SS`. */
export function formatCountdown(ms: number) {
    const { hours, minutes, seconds } = split(ms);
    const base = `${twoDigits(minutes)}:${twoDigits(seconds)}`;
    return hours > 0 ? `${hours}:${base}` : base;
}
