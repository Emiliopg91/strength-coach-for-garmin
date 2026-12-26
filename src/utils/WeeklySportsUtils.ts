import { ActivityListItem } from "./backend/models";

/**
 * What the weekly chart of the activities sums: how many there are, or their time, load, calories or
 * the Body Battery they drained.
 */
export type WeeklyMetric = "count" | "time" | "load" | "kcal" | "bodyBattery";

/** A week of the chart: its start in milliseconds and the sum of each sport, keyed by sport id. */
export interface SportsWeek {
    week: number;
    totals: Record<number, number>;
}

const metricOf = (activity: ActivityListItem, metric: WeeklyMetric) => {
    switch (metric) {
        case "count":
            return 1;
        case "time":
            return activity.timerTime;
        case "load":
            return activity.trainingLoad;
        case "kcal":
            return activity.activeCalories;
        case "bodyBattery": {
            // Not known in all of them, and never below 0: a calm one may recharge it
            const [start, end] = activity.bodyBattery ?? [0, 0];
            return Math.max(0, start - end);
        }
    }
};

/**
 * The weeks of the last `months` months, from the one holding the same day `months` months back to the
 * one holding `today`, each with the metric summed by sport, oldest first, and the sports found, from
 * the biggest total to the smallest, skipping those without any. Each week starts on the day
 * `startOfWeek` gives.
 */
export function weeklyBySport(
    activities: ActivityListItem[],
    metric: WeeklyMetric,
    today: Date,
    months: number,
    startOfWeek: (date: Date) => Date,
): [SportsWeek[], number[]] {
    const current = startOfWeek(today);
    const first = startOfWeek(
        new Date(
            today.getFullYear(),
            today.getMonth() - months,
            today.getDate(),
        ),
    );
    // Built from the calendar date, so a DST change doesn't move the week starts
    const starts: number[] = [];
    for (
        let day = first;
        day <= current;
        day = new Date(day.getFullYear(), day.getMonth(), day.getDate() + 7)
    ) {
        starts.push(day.getTime());
    }
    const result: SportsWeek[] = starts.map((week) => ({ week, totals: {} }));
    const sportTotals = new Map<number, number>();

    for (const activity of activities) {
        const time = activity.timestamp * 1000;
        if (time < starts[0]) {
            continue;
        }
        const index = starts.findLastIndex((start) => start <= time);
        const value = metricOf(activity, metric);
        // Nothing to add, or not measured, as in the activities registered by hand
        if (value == 0) {
            continue;
        }
        const totals = result[index].totals;
        totals[activity.sport] = (totals[activity.sport] ?? 0) + value;
        sportTotals.set(
            activity.sport,
            (sportTotals.get(activity.sport) ?? 0) + value,
        );
    }

    const sports = [...sportTotals.entries()]
        .filter(([, total]) => total > 0)
        .sort((a, b) => b[1] - a[1])
        .map(([sport]) => sport);
    return [result, sports];
}
