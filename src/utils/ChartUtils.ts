export class ChartUtils {
    /**
     * Local starts of month between two dates (all in seconds), for the ticks of a time axis. Skips the
     * same number of months between them when there are more than `max`.
     */
    public static monthTicks(from: number, to: number, max = 12): number[] {
        const first = new Date(from * 1000);
        const ticks: number[] = [];
        for (let i = 0; ; i++) {
            const month = new Date(
                first.getFullYear(),
                first.getMonth() + i,
                1,
            );
            const date = month.getTime() / 1000;
            if (date > to) {
                break;
            }
            if (date >= from) {
                ticks.push(date);
            }
        }
        const step = Math.max(1, Math.ceil(ticks.length / max));
        return ticks.filter((_, i) => i % step === 0);
    }
}
