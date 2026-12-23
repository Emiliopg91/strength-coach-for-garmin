import { describe, expect, it } from "vitest";
import { BodyCompositionUtils } from "@/utils/BodyCompositionUtils";
import {
    ActivityListItem,
    DailyActivity,
    Gender,
    WeightGoal,
    WeightUnit,
} from "@/utils/backend/models";

describe("BodyCompositionUtils", () => {
    it("divides the fat-free mass by the square of the height", () => {
        // 80 kg at 20% fat: 64 kg over 1.80 m squared
        expect(BodyCompositionUtils.ffmi(80, 20, 180)).toBeCloseTo(19.75, 2);
    });

    it("takes the basal metabolic rate from the fat-free mass", () => {
        const user = {
            gender: null,
            birthDate: null,
            height: null,
            dailyActivity: DailyActivity.Light,
            weightGoal: WeightGoal.Maintain,
        };
        expect(BodyCompositionUtils.bmr(80, 20, 0, user)).toBeCloseTo(
            1752.4,
            1,
        );
        expect(BodyCompositionUtils.bmr(80, 0, 0, user)).toBeUndefined();
    });

    it("falls back to Mifflin-St Jeor, with the age at the measurement", () => {
        const user = {
            gender: Gender.Male,
            birthDate: "1990-06-15",
            height: 180,
            dailyActivity: DailyActivity.Light,
            weightGoal: WeightGoal.Maintain,
        };
        const at = (day: number) => new Date(2020, 5, day, 12).getTime() / 1000;
        expect(BodyCompositionUtils.bmr(80, 0, at(14), user)).toBe(1785);
        expect(BodyCompositionUtils.bmr(80, 0, at(15), user)).toBe(1780);
    });

    it("averages the training over the days recorded, up to 28", () => {
        const day = 24 * 60 * 60;
        const activity = (timestamp: number) =>
            ({ timestamp, activeCalories: 280 }) as ActivityListItem;
        const average = (days: number[]) =>
            BodyCompositionUtils.dailyTrainingCalories(
                days.map((d) => activity(d * day)),
                50 * day * 1000,
            );
        expect(average([])).toBe(0);
        expect(average([40, 45])).toBeCloseTo(56, 2);
        expect(average([2, 30, 40])).toBeCloseTo(20, 2);
        // One without calories doesn't start the days recorded
        expect(
            BodyCompositionUtils.dailyTrainingCalories(
                [
                    { ...activity(30 * day), activeCalories: 0 },
                    activity(40 * day),
                    activity(45 * day),
                ],
                50 * day * 1000,
            ),
        ).toBeCloseTo(56, 2);
    });

    it("adds the training to the basal rate scaled by the daily activity", () => {
        expect(
            BodyCompositionUtils.maintenance(2000, DailyActivity.Light, 20),
        ).toBeCloseTo(2720, 2);
    });

    it("changes half a kilo or a pound a week, or a quarter or an eighth of them", () => {
        const kg = (goal: WeightGoal, unit: WeightUnit) =>
            BodyCompositionUtils.weeklyChangeKg(goal, unit);
        expect(kg(WeightGoal.LoseHalf, WeightUnit.Kilograms)).toBe(-0.5);
        expect(kg(WeightGoal.GainQuarter, WeightUnit.Kilograms)).toBe(0.25);
        expect(kg(WeightGoal.LoseEighth, WeightUnit.Kilograms)).toBe(-0.125);
        expect(kg(WeightGoal.Maintain, WeightUnit.Pounds)).toBe(0);
        expect(kg(WeightGoal.GainHalf, WeightUnit.Pounds)).toBeCloseTo(
            0.4536,
            4,
        );
        expect(
            BodyCompositionUtils.weeklyChange(
                WeightGoal.LoseQuarter,
                WeightUnit.Pounds,
            ),
        ).toBe(-0.5);
        expect(
            BodyCompositionUtils.weeklyChange(
                WeightGoal.GainEighth,
                WeightUnit.Pounds,
            ),
        ).toBe(0.25);
    });

    it("adds or takes the calories of the weekly change, down to the basal rate", () => {
        expect(BodyCompositionUtils.target(1750, 2500, -0.5)).toBe(1950);
        expect(BodyCompositionUtils.target(1750, 2500, 0.25)).toBe(2775);
        expect(BodyCompositionUtils.target(1750, 2500, 0)).toBe(2500);
        expect(BodyCompositionUtils.target(2200, 2500, -0.5)).toBe(2200);
    });

    it("has none without the height or the body fat", () => {
        expect(BodyCompositionUtils.ffmi(80, 20, null)).toBeUndefined();
        expect(BodyCompositionUtils.ffmi(80, 0, 180)).toBeUndefined();
    });
});
