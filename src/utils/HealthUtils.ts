import { DailyHealthItem } from "./backend/models";

/** Where the HRV of a night falls against the balanced baseline of the user. */
export type HrvStatus = "low" | "balanced" | "high";

export type HealthChartPoint = {
    /** Local midnight of the day, or of the first day of the group, Unix milliseconds */
    date: number;
    /** Local midnight of the last day of the group, Unix milliseconds; undefined for a day */
    to?: number;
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
    caloriesConsumed?: number;
    caloriesActive?: number;
    /** Burned in all: those that keep the weight */
    caloriesTotal?: number;
};

/** The views of the health chart. */
export type HealthChartView = "hrv" | "sleep" | "stress" | "steps" | "calories";

/**
 * How far back the health chart goes and how it groups the days: the last 28 days one by one, or
 * the last 6 months by weeks, or the last 12 months by months, the groups counted back from today.
 */
export type HealthChartPeriod = "daily" | "weekly" | "monthly";

/** Days the daily chart shows. */
const DAILY_DAYS = 28;
/** Months the weekly chart covers. */
const WEEKLY_MONTHS = 6;
/** Months the monthly chart shows. */
const MONTHLY_MONTHS = 12;

/** The metrics of a point, averaged in a group. */
const METRICS = [
    "hrv",
    "restingHr",
    "sleepScore",
    "sleepHours",
    "sleepStress",
    "stress",
    "bodyBatteryAtWake",
    "steps",
    "caloriesConsumed",
    "caloriesActive",
    "caloriesTotal",
] as const;

/** Local midnight `days` days after `date`, which may be negative. */
function addDays(date: Date, days: number): Date {
    return new Date(date.getFullYear(), date.getMonth(), date.getDate() + days);
}

/** Local midnight `months` months before `date`, on the same day or the last one of a shorter month. */
function monthsBefore(date: Date, months: number): Date {
    const year = date.getFullYear();
    const month = date.getMonth() - months;
    const lastDay = new Date(year, month + 1, 0).getDate();
    return new Date(year, month, Math.min(date.getDate(), lastDay));
}

/** The mean of the values, undefined without any. */
function mean(values: (number | undefined)[]): number | undefined {
    const present = values.filter((v) => v !== undefined);
    return present.length == 0
        ? undefined
        : present.reduce((a, b) => a + b, 0) / present.length;
}

export class HealthUtils {
    /** Time asleep as hours and minutes, like "6:05". */
    public static sleepTime(seconds: number): string {
        const minutes = Math.round(seconds / 60);
        return `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, "0")}`;
    }

    /** Time asleep, the sum of the stages of the sleep, in seconds; undefined without any. */
    public static sleepSeconds(day: DailyHealthItem): number | undefined {
        const stages = [
            day.deepSleepSeconds,
            day.lightSleepSeconds,
            day.remSleepSeconds,
        ].filter((s) => s != null);
        return stages.length == 0
            ? undefined
            : stages.reduce((a, b) => a + b, 0);
    }

    /**
     * Calories eaten minus maintenance and active ones, in kcal: negative is a deficit. Undefined
     * without the maintenance or the eaten ones; the active ones count as none when missing.
     */
    public static calorieBalance(day: DailyHealthItem): number | undefined {
        return day.caloriesTotal == null || day.caloriesConsumed == null
            ? undefined
            : day.caloriesConsumed -
                  (day.caloriesTotal + (day.caloriesActive ?? 0));
    }

    private static hours(seconds: number | undefined): number | undefined {
        return seconds === undefined ? undefined : seconds / 3600;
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

    /**
     * The points of the chart for `period`, oldest first, from the days as the backend lists them
     * (newest first). A group is the mean of its days with each value, leaving out those still
     * pending, whose values aren't final yet; groups without days are left out.
     */
    public static periodPoints(
        days: DailyHealthItem[],
        period: HealthChartPeriod,
        now: Date = new Date(),
    ): HealthChartPoint[] {
        const today = addDays(now, 0);
        if (period == "daily") {
            const from = addDays(today, 1 - DAILY_DAYS).getTime();
            return HealthUtils.chartPoints(
                days.filter((day) => day.date * 1000 >= from),
            );
        }

        // First and last day of each group, newest first
        const groups: [Date, Date][] = [];
        if (period == "weekly") {
            const from = addDays(monthsBefore(today, WEEKLY_MONTHS), 1);
            // Whole weeks only
            for (
                let start = addDays(today, -6);
                start >= from;
                start = addDays(start, -7)
            ) {
                groups.push([start, addDays(start, 6)]);
            }
        } else {
            for (let i = 0; i < MONTHLY_MONTHS; i++) {
                groups.push([
                    addDays(monthsBefore(today, i + 1), 1),
                    monthsBefore(today, i),
                ]);
            }
        }

        const points = HealthUtils.chartPoints(days.filter((d) => !d.pending));
        return groups
            .toReversed()
            .map(([first, last]) => {
                const start = first.getTime();
                const end = addDays(last, 1).getTime();
                const inGroup = points.filter(
                    (p) => p.date >= start && p.date < end,
                );
                if (inGroup.length == 0) {
                    return undefined;
                }
                const point: HealthChartPoint = {
                    date: start,
                    to: last.getTime(),
                };
                for (const key of METRICS) {
                    point[key] = mean(inGroup.map((p) => p[key]));
                }
                const lows = mean(inGroup.map((p) => p.baseline?.[0]));
                const highs = mean(inGroup.map((p) => p.baseline?.[1]));
                if (lows !== undefined && highs !== undefined) {
                    point.baseline = [Math.round(lows), Math.round(highs)];
                }
                return point;
            })
            .filter((p) => p !== undefined);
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
            sleepHours: HealthUtils.hours(HealthUtils.sleepSeconds(day)),
            sleepStress: day.sleepStress ?? undefined,
            stress: day.stress ?? undefined,
            bodyBatteryAtWake: day.bodyBatteryAtWake ?? undefined,
            steps: day.steps ?? undefined,
            caloriesConsumed: day.caloriesConsumed ?? undefined,
            caloriesActive: day.caloriesActive ?? undefined,
            caloriesTotal: day.caloriesTotal ?? undefined,
        }));
    }
}
