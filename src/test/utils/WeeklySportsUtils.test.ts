import { describe, expect, it } from "vitest";
import { startOfWeek } from "date-fns";
import { WeeklyMetric, weeklyBySport } from "@/utils/WeeklySportsUtils";
import { ActivityListItem } from "@/utils/backend/models";

const mondayStart = (date: Date) => startOfWeek(date, { weekStartsOn: 1 });

const activity = (
    date: Date,
    sport: number,
    overrides: Partial<ActivityListItem> = {},
): ActivityListItem => ({
    activeCalories: 100,
    bodyBattery: null,
    hasRecord: false,
    hadRecord: false,
    hasSets: false,
    hideStats: false,
    intensitySum: 0,
    intensitySets: 0,
    performanceSum: 0,
    performanceExercises: 0,
    name: "",
    sport,
    subSport: 0,
    timerTime: 600,
    timestamp: date.getTime() / 1000,
    trainingLoad: 50,
    ...overrides,
});

// Thursday
const today = new Date(2026, 11, 17, 12);

describe("weeklyBySport", () => {
    it("returns the weeks from the one of a month back to the current one, oldest first", () => {
        const [weeks] = weeklyBySport([], "count", today, 1, mondayStart);
        expect(weeks.map((w) => new Date(w.week))).toEqual([
            new Date(2026, 10, 16),
            new Date(2026, 10, 23),
            new Date(2026, 10, 30),
            new Date(2026, 11, 7),
            new Date(2026, 11, 14),
        ]);
        expect(weeks.every((w) => Object.keys(w.totals).length === 0)).toBe(
            true,
        );
    });

    it("sums the metric by week and sport", () => {
        const activities = [
            activity(new Date(2026, 11, 14, 8), 10),
            activity(new Date(2026, 11, 16, 8), 10, { trainingLoad: 30 }),
            activity(new Date(2026, 11, 13, 23), 1),
        ];
        const sum = (metric: WeeklyMetric) =>
            weeklyBySport(activities, metric, today, 1, mondayStart)[0];

        expect(sum("count").at(-2)!.totals).toEqual({ 1: 1 });
        expect(sum("count").at(-1)!.totals).toEqual({ 10: 2 });
        expect(sum("time").at(-1)!.totals).toEqual({ 10: 1200 });
        expect(sum("load").at(-1)!.totals).toEqual({ 10: 80 });
        expect(sum("kcal").at(-2)!.totals).toEqual({ 1: 100 });
    });

    it("sums the Body Battery drained, without the activities where it isn't known", () => {
        const activities = [
            activity(new Date(2026, 11, 14, 8), 10, { bodyBattery: [69, 55] }),
            activity(new Date(2026, 11, 15, 8), 10, { bodyBattery: [40, 37] }),
            activity(new Date(2026, 11, 16, 8), 10),
            // Recharged
            activity(new Date(2026, 11, 16, 9), 11, { bodyBattery: [30, 32] }),
        ];
        const [weeks, sports] = weeklyBySport(
            activities,
            "bodyBattery",
            today,
            1,
            mondayStart,
        );
        expect(weeks.at(-1)!.totals).toEqual({ 10: 17 });
        expect(sports).toEqual([10]);
    });

    it("leaves out the activities before the first week, counting those hidden from the stats", () => {
        const activities = [
            activity(new Date(2026, 10, 15, 8), 1),
            activity(new Date(2026, 11, 16, 8), 2, { hideStats: true }),
        ];
        const [weeks, sports] = weeklyBySport(
            activities,
            "count",
            today,
            1,
            mondayStart,
        );
        expect(weeks.at(0)!.totals).toEqual({});
        expect(weeks.at(-1)!.totals).toEqual({ 2: 1 });
        expect(sports).toEqual([2]);
    });

    it("orders the sports from the biggest total, skipping those without any", () => {
        const activities = [
            activity(new Date(2026, 11, 15, 8), 1, { trainingLoad: 10 }),
            activity(new Date(2026, 11, 16, 8), 2, { trainingLoad: 90 }),
            activity(new Date(2026, 11, 17, 8), 3, { trainingLoad: 0 }),
        ];
        const [weeks, sports] = weeklyBySport(
            activities,
            "load",
            today,
            1,
            mondayStart,
        );
        expect(sports).toEqual([2, 1]);
        expect(weeks.at(-1)!.totals).toEqual({ 1: 10, 2: 90 });
    });
});
