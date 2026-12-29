import { describe, expect, it } from "vitest";
import { BodyCompositionUtils } from "@/utils/BodyCompositionUtils";
import {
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

    it("adds the training to the basal rate scaled by the daily activity", () => {
        expect(
            BodyCompositionUtils.maintenance(2000, DailyActivity.Light, 20),
        ).toBeCloseTo(2720, 2);
    });

    it("changes half a kilo or a pound a week, or a quarter or an eighth of them", () => {
        const change = (goal: WeightGoal, unit: WeightUnit) =>
            BodyCompositionUtils.weeklyChange(goal, unit);
        expect(change(WeightGoal.LoseHalf, WeightUnit.Kilograms)).toBe(-0.5);
        expect(change(WeightGoal.LoseEighth, WeightUnit.Kilograms)).toBe(
            -0.125,
        );
        expect(change(WeightGoal.Maintain, WeightUnit.Pounds)).toBe(0);
        expect(change(WeightGoal.GainHalf, WeightUnit.Pounds)).toBe(1);
    });

    it("has none without the height or the body fat", () => {
        expect(BodyCompositionUtils.ffmi(80, 20, null)).toBeUndefined();
        expect(BodyCompositionUtils.ffmi(80, 0, 180)).toBeUndefined();
    });
});
