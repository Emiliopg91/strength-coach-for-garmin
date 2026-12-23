export class TimeUtils {
    /** Seconds as "MM:SS". */
    public static format(seconds: number): string {
        return `${String(Math.floor(seconds / 60)).padStart(2, "0")}:${String(seconds % 60).padStart(2, "0")}`;
    }

    /**
     * Seconds typed as "MM:SS", "M:S" or bare minutes, or null for keystrokes that break the pattern
     * (including seconds over 59), which are dropped.
     */
    public static parse(value: string): number | null {
        if (!/^\d{0,3}(:([0-5]\d?)?)?$/.test(value)) {
            return null;
        }
        const [minutes, seconds = 0] = value
            .split(":")
            .map((p) => parseInt(p) || 0);
        return minutes * 60 + seconds;
    }
}
