import { describe, expect, it } from "vitest";
import { HealthUtils } from "@/utils/HealthUtils";
import { DailyHealthItem } from "@/utils/backend/models";

const day = (overrides: Partial<DailyHealthItem>): DailyHealthItem => ({
    date: 0,
    hrv: null,
    hrvBaselineLow: null,
    hrvBaselineHigh: null,
    sleepScore: null,
    sleepSeconds: null,
    sleepStress: null,
    steps: null,
    stress: null,
    restingHr: null,
    bodyBatteryCharged: null,
    bodyBatteryDrained: null,
    bodyBatteryAtWake: null,
    moderateMinutes: null,
    vigorousMinutes: null,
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
                sleepSeconds: 22500,
                sleepStress: 13,
                stress: 42,
                bodyBatteryAtWake: 65,
                steps: 14965,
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
});
