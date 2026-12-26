import { DailyHealthItem } from "./backend/models";

/** Where the HRV of a night falls against the balanced baseline of the user. */
export type HrvStatus = "low" | "balanced" | "high";

export type HealthChartPoint = {
    /** Local midnight of the day, or of the first day of the group, Unix milliseconds */
    date: number;
    /** Local midnight of the last day of the group, Unix milliseconds; undefined for a day */
    to?: number;
    hrv?: number;
    /** Mean of the HRV of the nights of the average up to the end of this point: 7 days, 4 weeks or 3 months */
    hrvAverage?: number;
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
    stepsGoal?: number;
    caloriesConsumed?: number;
    /** Mean of the calorie balance of the days of the average up to this one; daily points only */
    calorieBalanceAverage?: number;
    caloriesActive?: number;
    /** Burned at rest: the total but the active ones */
    caloriesResting?: number;
    /** Burned in all, resting and active */
    caloriesTotal?: number;
};

/** The views of the health chart. */
export type HealthChartView = "hrv" | "sleep" | "stress" | "steps" | "calories";

/**
 * How far back the health chart goes and how it groups the days: the last 28 days one by one, or
 * the last 6 months by weeks, or the last 12 months by months, the groups counted back from today;
 * or the last 28 days by the day of the week.
 */
export type HealthChartPeriod = "daily" | "weekly" | "monthly" | "weekday";

/** Macronutrients of a day, in grams; null those not entered. */
export type Macros = Pick<DailyHealthItem, "protein" | "carbs" | "fat">;

/** Energy of a gram of each macronutrient, in kcal. */
const KCAL_PER_GRAM = { protein: 4, carbs: 4, fat: 9 };
/**
 * Most the macronutrients may differ from the calories consumed to match them, in kcal: what
 * rounding each to whole grams may take.
 */
const MACROS_MARGIN = 8;
/** Most grams of a macronutrient that can be entered. */
export const MAX_MACRO = 2000;

/** Days the daily chart shows. */
const DAILY_DAYS = 28;
/** Days of the moving averages of the HRV and the calorie balance, the day itself included. */
const AVERAGE_DAYS = 7;
/** Weeks of the moving average of the HRV in the weekly chart, the week itself included. */
const AVERAGE_WEEKS = 4;
/** Months of the moving average of the HRV in the monthly chart, the month itself included. */
const AVERAGE_MONTHS = 3;
/** Months the weekly chart covers. */
const WEEKLY_MONTHS = 6;
/** Days the chart by day of the week covers: whole weeks, so each has as many days. */
const WEEKDAY_DAYS = 28;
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
    "stepsGoal",
    "caloriesConsumed",
    "caloriesActive",
    "caloriesResting",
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
     * Calories eaten minus those burned in all, active ones included, in kcal: negative is a
     * deficit. Undefined without either. Of a day or of a point of the chart.
     */
    public static calorieBalance(day: {
        caloriesConsumed?: number | null;
        caloriesTotal?: number | null;
    }): number | undefined {
        return day.caloriesTotal == null || day.caloriesConsumed == null
            ? undefined
            : day.caloriesConsumed - day.caloriesTotal;
    }

    /** Calories burned at rest, the total but the active ones; undefined without either. */
    private static restingCalories(day: DailyHealthItem): number | undefined {
        return day.caloriesTotal == null || day.caloriesActive == null
            ? undefined
            : day.caloriesTotal - day.caloriesActive;
    }

    /** Calories burned at rest in the last whole day of `days` (newest first), if any. */
    public static dailyRestingCalories(
        days: DailyHealthItem[],
    ): number | undefined {
        const last = days.find(
            (day) =>
                !day.pending && HealthUtils.restingCalories(day) !== undefined,
        );
        return last && HealthUtils.restingCalories(last);
    }

    /**
     * Total calories `day` would end with by only resting until midnight: its active ones and
     * those at rest of a whole day, `dailyResting`. Undefined for a day over or without the data.
     */
    public static projectedCalories(
        day: DailyHealthItem,
        dailyResting: number | undefined,
    ): number | undefined {
        if (
            !day.pending ||
            dailyResting === undefined ||
            day.caloriesTotal == null ||
            day.caloriesActive == null
        ) {
            return undefined;
        }
        return Math.max(day.caloriesTotal, day.caloriesActive + dailyResting);
    }

    /** Calories the macronutrients add up to; undefined unless all are entered. */
    public static macrosCalories(macros: Macros): number | undefined {
        const { protein, carbs, fat } = macros;
        return protein == null || carbs == null || fat == null
            ? undefined
            : protein * KCAL_PER_GRAM.protein +
                  carbs * KCAL_PER_GRAM.carbs +
                  fat * KCAL_PER_GRAM.fat;
    }

    /**
     * Whether the macronutrients of `day` don't match the calories consumed. Never with one of
     * them not entered, without calories consumed or while the day is pending, as they may change.
     */
    public static macrosMismatch(day: DailyHealthItem): boolean {
        const calories = HealthUtils.macrosCalories(day);
        return (
            !day.pending &&
            calories !== undefined &&
            day.caloriesConsumed != null &&
            Math.abs(calories - day.caloriesConsumed) > MACROS_MARGIN
        );
    }

    /** Grams as typed: null when empty, undefined when not valid. */
    public static parseMacro(text: string): number | null | undefined {
        if (text === "") return null;
        const grams = Number(text);
        return Number.isInteger(grams) && grams >= 0 && grams <= MAX_MACRO
            ? grams
            : undefined;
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
        period: Exclude<HealthChartPeriod, "weekday">,
        now: Date = new Date(),
    ): HealthChartPoint[] {
        const today = addDays(now, 0);
        if (period == "daily") {
            const from = addDays(today, 1 - DAILY_DAYS).getTime();
            return HealthUtils.chartPoints(
                days.filter((day) => day.date * 1000 >= from),
            ).map((point) => ({
                ...point,
                // The HRV of a pending day is final: its night is over
                hrvAverage: HealthUtils.movingAverage(
                    days,
                    point.date,
                    (day) => day.hrv ?? undefined,
                ),
                // The calories of a pending day aren't
                calorieBalanceAverage: HealthUtils.movingAverage(
                    days,
                    point.date,
                    (day) =>
                        day.pending
                            ? undefined
                            : HealthUtils.calorieBalance(day),
                ),
            }));
        }

        // First and last day of each group and first one of its moving average, newest first
        const groups: [Date, Date, Date][] = [];
        if (period == "weekly") {
            const from = addDays(monthsBefore(today, WEEKLY_MONTHS), 1);
            // Whole weeks only
            for (
                let start = addDays(today, -6);
                start >= from;
                start = addDays(start, -7)
            ) {
                groups.push([
                    start,
                    addDays(start, 6),
                    addDays(start, -7 * (AVERAGE_WEEKS - 1)),
                ]);
            }
        } else {
            for (let i = 0; i < MONTHLY_MONTHS; i++) {
                groups.push([
                    addDays(monthsBefore(today, i + 1), 1),
                    monthsBefore(today, i),
                    addDays(monthsBefore(today, i + AVERAGE_MONTHS), 1),
                ]);
            }
        }

        const points = HealthUtils.chartPoints(days.filter((d) => !d.pending));
        return groups
            .toReversed()
            .map(([first, last, averageFrom]) => {
                const start = first.getTime();
                const end = addDays(last, 1).getTime();
                const inGroup = points.filter(
                    (p) => p.date >= start && p.date < end,
                );
                if (inGroup.length == 0) {
                    return undefined;
                }
                return {
                    ...HealthUtils.averagePoint(start, inGroup),
                    to: last.getTime(),
                    hrvAverage: mean(
                        points
                            .filter(
                                (p) =>
                                    p.date >= averageFrom.getTime() &&
                                    p.date < end,
                            )
                            .map((p) => p.hrv),
                    ),
                };
            })
            .filter((p) => p !== undefined);
    }

    /**
     * The points of the chart by day of the week: the mean of the Mondays of the last 28 days, of
     * the Tuesdays... Each is dated on its day of the week that starts at `weekStart`, which sets
     * their order. Leaves out the days still pending and the days of the week without any.
     */
    public static weekdayPoints(
        days: DailyHealthItem[],
        weekStart: Date,
        now: Date = new Date(),
    ): HealthChartPoint[] {
        const from = addDays(now, 1 - WEEKDAY_DAYS).getTime();
        const points = HealthUtils.chartPoints(
            days.filter((day) => !day.pending && day.date * 1000 >= from),
        );
        return Array.from({ length: 7 }, (_, i) => addDays(weekStart, i))
            .map((date) => ({
                date,
                inGroup: points.filter(
                    (p) => new Date(p.date).getDay() == date.getDay(),
                ),
            }))
            .filter(({ inGroup }) => inGroup.length > 0)
            .map(({ date, inGroup }) =>
                HealthUtils.averagePoint(date.getTime(), inGroup),
            );
    }

    /** A point at `date` with the mean of each metric, and of the baseline, of `points`. */
    private static averagePoint(
        date: number,
        points: HealthChartPoint[],
    ): HealthChartPoint {
        const point: HealthChartPoint = { date };
        for (const key of METRICS) {
            point[key] = mean(points.map((p) => p[key]));
        }
        const low = mean(points.map((p) => p.baseline?.[0]));
        const high = mean(points.map((p) => p.baseline?.[1]));
        if (low !== undefined && high !== undefined) {
            point.baseline = [Math.round(low), Math.round(high)];
        }
        return point;
    }

    /**
     * Mean of the values of the days of the average up to the day at `date` (Unix milliseconds),
     * leaving out those without one; undefined without any.
     */
    private static movingAverage(
        days: DailyHealthItem[],
        date: number,
        valueOf: (day: DailyHealthItem) => number | undefined,
    ): number | undefined {
        const from = addDays(new Date(date), 1 - AVERAGE_DAYS).getTime();
        return mean(
            days
                .filter((d) => d.date * 1000 >= from && d.date * 1000 <= date)
                .map(valueOf),
        );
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
            stepsGoal: day.stepsGoal ?? undefined,
            caloriesConsumed: day.caloriesConsumed ?? undefined,
            caloriesActive: day.caloriesActive ?? undefined,
            caloriesResting: HealthUtils.restingCalories(day),
            caloriesTotal: day.caloriesTotal ?? undefined,
        }));
    }
}
