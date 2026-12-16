import { describe, expect, it } from "vitest";
import { BodyMetricsUtils } from "@/utils/BodyMetricsUtils";
import {
    ActivityListItem,
    BodyMetricListItem,
    DailyActivity,
    Gender,
} from "@/utils/backend/models";

describe("BodyMetricsUtils", () => {
    it("divides the fat-free mass by the square of the height", () => {
        // 80 kg at 20% fat: 64 kg over 1.80 m squared
        expect(BodyMetricsUtils.ffmi(80, 20, 180)).toBeCloseTo(19.75, 2);
    });

    it("takes the basal metabolic rate from the fat-free mass", () => {
        const user = {
            gender: null,
            birthDate: null,
            height: null,
            dailyActivity: DailyActivity.Light,
            targetWeight: null,
        };
        expect(BodyMetricsUtils.bmr(80, 20, 0, user)).toBeCloseTo(1752.4, 1);
        expect(BodyMetricsUtils.bmr(80, 0, 0, user)).toBeUndefined();
    });

    it("falls back to Mifflin-St Jeor, with the age at the measurement", () => {
        const user = {
            gender: Gender.Male,
            birthDate: "1990-06-15",
            height: 180,
            dailyActivity: DailyActivity.Light,
            targetWeight: null,
        };
        const at = (day: number) => new Date(2020, 5, day, 12).getTime() / 1000;
        expect(BodyMetricsUtils.bmr(80, 0, at(14), user)).toBe(1785);
        expect(BodyMetricsUtils.bmr(80, 0, at(15), user)).toBe(1780);
    });

    it("averages the training over the days recorded, up to 28", () => {
        const day = 24 * 60 * 60;
        const activity = (timestamp: number) =>
            ({ timestamp, activeCalories: 280 }) as ActivityListItem;
        const average = (days: number[]) =>
            BodyMetricsUtils.dailyTrainingCalories(
                days.map((d) => activity(d * day)),
                50 * day * 1000,
            );
        expect(average([])).toBe(0);
        expect(average([40, 45])).toBeCloseTo(56, 2);
        expect(average([2, 30, 40])).toBeCloseTo(20, 2);
    });

    it("adds the training to the basal rate scaled by the daily activity", () => {
        expect(
            BodyMetricsUtils.maintenance(2000, DailyActivity.Light, 20),
        ).toBeCloseTo(2720, 2);
    });

    it("cuts or bulks towards the target weight, from the average of the last week", () => {
        const day = 24 * 60 * 60;
        const measure = (date: number, weight: number) =>
            ({ date: date * day, weight }) as BodyMetricListItem;
        const measures = [measure(30, 81), measure(27, 79), measure(20, 120)];
        const target = (bmr: number, kg: number) =>
            BodyMetricsUtils.target(bmr, 2500, measures, kg);
        expect(target(1750, 70)).toBeCloseTo(2060, 2);
        expect(target(1750, 90)).toBeCloseTo(2720, 2);
        expect(target(1750, 80.3)).toBe(2500);
        expect(target(2200, 70)).toBe(2200);
    });

    it("has none without the height or the body fat", () => {
        expect(BodyMetricsUtils.ffmi(80, 20, null)).toBeUndefined();
        expect(BodyMetricsUtils.ffmi(80, 0, 180)).toBeUndefined();
    });
});
