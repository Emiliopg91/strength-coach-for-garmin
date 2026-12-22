import { DailyHealthItem } from "./backend/models";

/** Where the HRV of a night falls against the balanced baseline of the user. */
export type HrvStatus = "low" | "balanced" | "high";

export type HealthChartPoint = {
    /** Local midnight of the day, Unix milliseconds */
    date: number;
    hrv?: number;
    /** Low and high bounds of the balanced HRV baseline */
    baseline?: [number, number];
    restingHr?: number;
    sleepScore?: number;
    /** Time asleep, in hours */
    sleepHours?: number;
    sleepStress?: number;
    stress?: number;
    bodyBatteryAtWake?: number;
    steps?: number;
};

/** The views of the health chart. */
export type HealthChartView = "hrv" | "sleep" | "stress" | "steps";

export class HealthUtils {
    /** Time asleep as hours and minutes, like "6:05". */
    public static sleepTime(seconds: number): string {
        const minutes = Math.round(seconds / 60);
        return `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, "0")}`;
    }

    /** The HRV of the night against its baseline, undefined without either. */
    public static hrvStatus(day: DailyHealthItem): HrvStatus | undefined {
        const { hrv, hrvBaselineLow, hrvBaselineHigh } = day;
        if (hrv == null || hrvBaselineLow == null || hrvBaselineHigh == null) {
            return undefined;
        }
        if (hrv < hrvBaselineLow) return "low";
        if (hrv > hrvBaselineHigh) return "high";
        return "balanced";
    }

    /** The points of the chart, oldest first, from the days as the backend lists them (newest first). */
    public static chartPoints(days: DailyHealthItem[]): HealthChartPoint[] {
        return days.toReversed().map((day) => ({
            date: day.date * 1000,
            hrv: day.hrv ?? undefined,
            baseline:
                day.hrvBaselineLow != null && day.hrvBaselineHigh != null
                    ? [day.hrvBaselineLow, day.hrvBaselineHigh]
                    : undefined,
            restingHr: day.restingHr ?? undefined,
            sleepScore: day.sleepScore ?? undefined,
            sleepHours:
                day.sleepSeconds == null ? undefined : day.sleepSeconds / 3600,
            sleepStress: day.sleepStress ?? undefined,
            stress: day.stress ?? undefined,
            bodyBatteryAtWake: day.bodyBatteryAtWake ?? undefined,
            steps: day.steps ?? undefined,
        }));
    }
}
