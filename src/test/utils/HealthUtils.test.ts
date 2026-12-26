import { describe, expect, it } from "vitest";
import { HealthUtils } from "@/utils/HealthUtils";
import { DailyHealthItem } from "@/utils/backend/models";

const day = (overrides: Partial<DailyHealthItem>): DailyHealthItem => ({
    date: 0,
    hrv: null,
    hrvBaselineLow: null,
    hrvBaselineHigh: null,
    sleepScore: null,
    sleepStress: null,
    steps: null,
    stepsGoal: null,
    stress: null,
    restingHr: null,
    bodyBatteryCharged: null,
    bodyBatteryDrained: null,
    bodyBatteryAtWake: null,
    bodyBatteryLatest: null,
    moderateMinutes: null,
    vigorousMinutes: null,
    deepSleepSeconds: null,
    lightSleepSeconds: null,
    remSleepSeconds: null,
    awakeSeconds: null,
    sleepStart: null,
    sleepEnd: null,
    caloriesConsumed: null,
    caloriesActive: null,
    caloriesTotal: null,
    protein: null,
    carbs: null,
    fat: null,
    pending: false,
    ...overrides,
});

describe("HealthUtils", () => {
    it("formats the time asleep as hours and minutes", () => {
        expect(HealthUtils.sleepTime(22380)).toBe("6:13");
        expect(HealthUtils.sleepTime(21600)).toBe("6:00");
        expect(HealthUtils.sleepTime(3570)).toBe("1:00");
        expect(HealthUtils.sleepTime(300)).toBe("0:05");
    });

    it("adds up the stages of the sleep into the time asleep", () => {
        expect(
            HealthUtils.sleepSeconds(
                day({
                    deepSleepSeconds: 6180,
                    lightSleepSeconds: 14520,
                    remSleepSeconds: 1680,
                    awakeSeconds: 240,
                }),
            ),
        ).toBe(22380);
        expect(HealthUtils.sleepSeconds(day({ lightSleepSeconds: 3600 }))).toBe(
            3600,
        );
        expect(HealthUtils.sleepSeconds(day({}))).toBeUndefined();
    });

    it("projects the total calories of a day not over yet", () => {
        const today = day({
            pending: true,
            caloriesTotal: 1860,
            caloriesActive: 284,
        });
        const days = [
            today,
            day({}),
            day({ caloriesTotal: 2406, caloriesActive: 314 }),
            day({ caloriesTotal: 2699, caloriesActive: 600 }),
        ];
        const resting = HealthUtils.dailyRestingCalories(days);
        expect(resting).toBe(2092);
        expect(HealthUtils.projectedCalories(today, resting)).toBe(2376);
        // Never below those already burned
        expect(HealthUtils.projectedCalories(today, 1500)).toBe(1860);
        // Over, or without the data
        expect(HealthUtils.projectedCalories(days[2], resting)).toBeUndefined();
        expect(HealthUtils.projectedCalories(today, undefined)).toBeUndefined();
        expect(
            HealthUtils.projectedCalories(day({ pending: true }), resting),
        ).toBeUndefined();
        expect(HealthUtils.dailyRestingCalories([today])).toBeUndefined();
    });

    it("tells the days whose macros don't match the calories consumed", () => {
        const macros = { protein: 160, carbs: 320, fat: 90 };
        const eaten = (overrides: Partial<DailyHealthItem>) =>
            HealthUtils.macrosMismatch(
                day({ ...macros, caloriesConsumed: 2730, ...overrides }),
            );
        expect(HealthUtils.macrosCalories(macros)).toBe(2730);
        expect(eaten({})).toBe(false);
        // Up to what rounding the grams may take
        expect(eaten({ caloriesConsumed: 2738 })).toBe(false);
        expect(eaten({ caloriesConsumed: 2722 })).toBe(false);
        expect(eaten({ caloriesConsumed: 2739 })).toBe(true);
        expect(eaten({ caloriesConsumed: 2721 })).toBe(true);
        // A zero is a value, a macro not entered isn't
        expect(eaten({ fat: 0 })).toBe(true);
        expect(eaten({ fat: 0, caloriesConsumed: 1920 })).toBe(false);
        expect(eaten({ fat: null })).toBe(false);
        // Nothing to compare with, or not final yet
        expect(eaten({ caloriesConsumed: null })).toBe(false);
        expect(eaten({ caloriesConsumed: 2000, pending: true })).toBe(false);
    });

    it("reads the grams of a macro", () => {
        expect(HealthUtils.parseMacro("")).toBeNull();
        expect(HealthUtils.parseMacro("0")).toBe(0);
        expect(HealthUtils.parseMacro("160")).toBe(160);
        expect(HealthUtils.parseMacro("160.5")).toBeUndefined();
        expect(HealthUtils.parseMacro("-1")).toBeUndefined();
        expect(HealthUtils.parseMacro("2001")).toBeUndefined();
    });

    it("works out the calorie balance from the burned and consumed ones", () => {
        expect(
            HealthUtils.calorieBalance(
                day({
                    caloriesTotal: 2327,
                    caloriesActive: 370,
                    caloriesConsumed: 2625,
                }),
            ),
        ).toBe(298);
        expect(
            HealthUtils.calorieBalance(
                day({ caloriesTotal: 3147, caloriesConsumed: 2677 }),
            ),
        ).toBe(-470);
        expect(
            HealthUtils.calorieBalance(day({ caloriesTotal: 2327 })),
        ).toBeUndefined();
        expect(
            HealthUtils.calorieBalance(day({ caloriesConsumed: 2625 })),
        ).toBeUndefined();
    });

    it("places the HRV against its baseline", () => {
        const baseline = { hrvBaselineLow: 60, hrvBaselineHigh: 73 };
        expect(HealthUtils.hrvStatus(day({ hrv: 58, ...baseline }))).toBe(
            "low",
        );
        expect(HealthUtils.hrvStatus(day({ hrv: 60, ...baseline }))).toBe(
            "balanced",
        );
        expect(HealthUtils.hrvStatus(day({ hrv: 74, ...baseline }))).toBe(
            "high",
        );
        expect(HealthUtils.hrvStatus(day({ hrv: 58 }))).toBeUndefined();
        expect(HealthUtils.hrvStatus(day(baseline))).toBeUndefined();
    });

    it("builds the chart points oldest first", () => {
        const points = HealthUtils.chartPoints([
            day({
                date: 200,
                hrv: 58,
                hrvBaselineLow: 60,
                hrvBaselineHigh: 73,
            }),
            day({
                date: 100,
                restingHr: 55,
                sleepScore: 89,
                deepSleepSeconds: 5400,
                lightSleepSeconds: 13500,
                remSleepSeconds: 3600,
                sleepStress: 13,
                stress: 42,
                bodyBatteryAtWake: 65,
                steps: 14965,
                stepsGoal: 11100,
                caloriesActive: 615,
                caloriesTotal: 2714,
            }),
        ]);

        expect(points).toEqual([
            {
                date: 100_000,
                hrv: undefined,
                baseline: undefined,
                restingHr: 55,
                sleepScore: 89,
                sleepHours: 6.25,
                sleepStress: 13,
                stress: 42,
                bodyBatteryAtWake: 65,
                steps: 14965,
                stepsGoal: 11100,
                caloriesActive: 615,
                caloriesResting: 2099,
                caloriesTotal: 2714,
            },
            {
                date: 200_000,
                hrv: 58,
                baseline: [60, 73],
                restingHr: undefined,
                sleepScore: undefined,
                sleepHours: undefined,
                sleepStress: undefined,
                stress: undefined,
                bodyBatteryAtWake: undefined,
                steps: undefined,
            },
        ]);
    });

    describe("periodPoints", () => {
        // Local midnight of a day, Unix seconds
        const at = (y: number, m: number, d: number) =>
            new Date(y, m - 1, d).getTime() / 1000;
        const now = new Date(2026, 11, 22, 18, 30);

        it("keeps the last 28 days one by one", () => {
            const days = [
                day({ date: at(2026, 12, 22), hrv: 70 }),
                day({ date: at(2026, 11, 25), hrv: 60 }),
                day({ date: at(2026, 11, 24), hrv: 50 }),
            ];
            const points = HealthUtils.periodPoints(days, "daily", now);
            expect(points.map((p) => p.hrv)).toEqual([60, 70]);
            expect(points[0].to).toBeUndefined();
        });

        it("averages the calorie balance of the 7 days up to each day, leaving out pending days", () => {
            const balance = (date: number, consumed: number, pending = false) =>
                day({
                    date,
                    caloriesConsumed: consumed,
                    caloriesTotal: 2000,
                    pending,
                });
            const days = [
                balance(at(2026, 12, 22), 500, true),
                balance(at(2026, 12, 21), 2000),
                balance(at(2026, 12, 16), 2300),
                balance(at(2026, 12, 15), 1100),
                day({ date: at(2026, 12, 14), caloriesConsumed: 1500 }),
            ];
            const points = HealthUtils.periodPoints(days, "daily", now);
            expect(points.map((p) => p.calorieBalanceAverage)).toEqual([
                undefined,
                -900,
                -300,
                -200,
                150,
            ]);
            expect(
                HealthUtils.periodPoints(days, "weekly", now)[0]
                    .calorieBalanceAverage,
            ).toBeUndefined();
        });

        it("averages the HRV of the 7 nights up to each day, pending days included", () => {
            const days = [
                day({ date: at(2026, 12, 22), hrv: 50, pending: true }),
                day({ date: at(2026, 12, 21) }),
                day({ date: at(2026, 12, 16), hrv: 70 }),
                day({ date: at(2026, 12, 15), hrv: 60 }),
            ];
            const points = HealthUtils.periodPoints(days, "daily", now);
            expect(points.map((p) => p.hrvAverage)).toEqual([60, 65, 65, 60]);
        });

        it("averages the HRV of the 4 weeks or 3 months up to each group", () => {
            const days = [
                day({ date: at(2026, 12, 22), hrv: 80 }),
                day({ date: at(2026, 11, 25), hrv: 60 }),
                day({ date: at(2026, 11, 24), hrv: 40 }),
                day({ date: at(2026, 9, 23), hrv: 100 }),
                day({ date: at(2026, 9, 22), hrv: 20 }),
            ];
            const averages = (period: "weekly" | "monthly") =>
                HealthUtils.periodPoints(days, period, now).map(
                    (p) => p.hrvAverage,
                );
            expect(averages("weekly")).toEqual([20, 60, 40, 50, 70]);
            expect(averages("monthly")).toEqual([20, 60, 70]);
        });

        it("averages weeks counted back from today, leaving out pending days", () => {
            const days = [
                day({ date: at(2026, 12, 22), steps: 1000, pending: true }),
                day({
                    date: at(2026, 12, 21),
                    steps: 8000,
                    stepsGoal: 9000,
                    hrv: 60,
                }),
                day({
                    date: at(2026, 12, 16),
                    steps: 10000,
                    stepsGoal: 10000,
                    hrv: 70,
                }),
                day({ date: at(2026, 12, 15), steps: 4000 }),
                day({ date: at(2026, 6, 24), steps: 3000 }),
                day({ date: at(2026, 6, 23), steps: 2000 }),
            ];
            const points = HealthUtils.periodPoints(days, "weekly", now);
            expect(points).toEqual([
                {
                    date: at(2026, 6, 24) * 1000,
                    to: at(2026, 6, 30) * 1000,
                    steps: 3000,
                },
                {
                    date: at(2026, 12, 9) * 1000,
                    to: at(2026, 12, 15) * 1000,
                    steps: 4000,
                },
                {
                    date: at(2026, 12, 16) * 1000,
                    to: at(2026, 12, 22) * 1000,
                    steps: 9000,
                    stepsGoal: 9500,
                    hrv: 65,
                    hrvAverage: 65,
                },
            ]);
        });

        it("averages months counted back from today, with the mean baseline", () => {
            const baseline = (low: number, high: number) => ({
                hrvBaselineLow: low,
                hrvBaselineHigh: high,
            });
            const days = [
                day({ date: at(2026, 12, 22), ...baseline(60, 70) }),
                day({ date: at(2026, 11, 23), ...baseline(62, 73) }),
                day({ date: at(2026, 11, 22), lightSleepSeconds: 7200 }),
                day({ date: at(2025, 12, 23), deepSleepSeconds: 3600 }),
                day({ date: at(2025, 12, 22), remSleepSeconds: 1800 }),
            ];
            const points = HealthUtils.periodPoints(days, "monthly", now);
            expect(points).toEqual([
                {
                    date: at(2025, 12, 23) * 1000,
                    to: at(2026, 1, 22) * 1000,
                    sleepHours: 1,
                },
                {
                    date: at(2026, 10, 23) * 1000,
                    to: at(2026, 11, 22) * 1000,
                    sleepHours: 2,
                },
                {
                    date: at(2026, 11, 23) * 1000,
                    to: at(2026, 12, 22) * 1000,
                    baseline: [61, 72],
                },
            ]);
        });

        it("averages the last 28 days by day of the week, in the order of the week", () => {
            const days = [
                // A Tuesday
                day({ date: at(2026, 12, 22), steps: 100, pending: true }),
                day({ date: at(2026, 12, 21), steps: 8000 }),
                day({ date: at(2026, 12, 20), steps: 3000 }),
                day({
                    date: at(2026, 12, 15),
                    steps: 5000,
                    hrvBaselineLow: 60,
                    hrvBaselineHigh: 70,
                }),
                day({ date: at(2026, 12, 14), steps: 10000, hrv: 60 }),
                day({ date: at(2026, 12, 1), steps: 7000 }),
                day({ date: at(2026, 11, 24), steps: 1000 }),
            ];
            const monday = {
                date: at(2026, 12, 21) * 1000,
                steps: 9000,
                hrv: 60,
            };
            const tuesday = {
                date: at(2026, 12, 22) * 1000,
                steps: 6000,
                baseline: [60, 70],
            };
            expect(
                HealthUtils.weekdayPoints(days, new Date(2026, 11, 21), now),
            ).toEqual([
                monday,
                tuesday,
                { date: at(2026, 12, 27) * 1000, steps: 3000 },
            ]);
            expect(
                HealthUtils.weekdayPoints(days, new Date(2026, 11, 20), now),
            ).toEqual([
                { date: at(2026, 12, 20) * 1000, steps: 3000 },
                monday,
                tuesday,
            ]);
        });
    });
});
