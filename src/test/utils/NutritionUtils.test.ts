import { describe, expect, it } from "vitest";
import {
    ActivityListItem,
    BodyCompositionItem,
    DailyActivity,
    NutritionItem,
    UserData,
    WeightGoal,
} from "@/utils/backend/models";
import { NutritionUtils } from "@/utils/NutritionUtils";

const at = (month: number, day: number, hour = 0) =>
    new Date(2026, month - 1, day, hour).getTime() / 1000;
const NOW = at(12, 28, 13) * 1000;

const user: UserData = {
    gender: null,
    birthDate: null,
    height: null,
    dailyActivity: DailyActivity.Light,
    weightGoal: WeightGoal.Maintain,
};
const item = (overrides: Partial<NutritionItem>): NutritionItem => ({
    date: at(12, 28),
    caloriesConsumed: null,
    caloriesActive: null,
    caloriesTotal: null,
    protein: null,
    carbs: null,
    fat: null,
    macrosEntered: false,
    pending: false,
    ...overrides,
});
const activity = (timestamp: number, activeCalories: number) =>
    ({ timestamp, activeCalories }) as ActivityListItem;
// The basal rate is 370 + 21.6 per kg of the fat-free mass
const body = (date: number, weight: number) =>
    ({ date, weight, fatRatio: 20 }) as BodyCompositionItem;

describe("NutritionUtils", () => {
    it("lists the days without data, newest first", () => {
        const days = NutritionUtils.days(
            [item({ date: at(12, 26), protein: 150, macrosEntered: true })],
            [],
            [],
            user,
            NOW,
        );

        expect(days).toHaveLength(90);
        expect(days.slice(0, 3).map((d) => [d.date, d.protein])).toEqual([
            [at(12, 28), null],
            [at(12, 27), null],
            [at(12, 26), 150],
        ]);
        // Not over yet
        expect(days.map((d) => d.pending).indexOf(true)).toBe(0);
        expect(days.filter((d) => d.pending)).toHaveLength(1);
        // Nothing to estimate from
        expect(days[0].caloriesTotal).toBeNull();
        expect(days[0].caloriesEstimated).toBe(false);
    });

    it("goes back to the first day with data", () => {
        const days = NutritionUtils.days(
            [item({ date: at(3, 1) })],
            [],
            [],
            user,
            NOW,
        );
        expect(days.at(-1)?.date).toBe(at(3, 1));
        // One a day, across the changes of hour
        expect(days).toHaveLength(303);
    });

    it("estimates the calories burned that Connect doesn't tell", () => {
        const days = NutritionUtils.days(
            [
                item({
                    date: at(12, 27),
                    caloriesTotal: 2700,
                    caloriesActive: 600,
                }),
            ],
            [
                activity(at(12, 28, 9), 200),
                activity(at(12, 28, 12), 100),
                activity(at(12, 27, 9), 400),
            ],
            [body(at(12, 28), 80), body(at(12, 20), 90)],
            user,
            NOW,
        );
        const burned = days.map((d) => [
            d.caloriesTotal,
            d.caloriesActive,
            d.caloriesEstimated,
        ]);

        // 1752.4 at rest, times 1.35, plus the activities
        expect(burned[0]).toEqual([2666, 914, true]);
        expect(burned[1]).toEqual([2700, 600, false]);
        // With the weight of the 20th, also before it: 1925.2 at rest
        expect(burned[2]).toEqual([2599, 674, true]);
        expect(burned[20]).toEqual([2599, 674, true]);
    });
});
