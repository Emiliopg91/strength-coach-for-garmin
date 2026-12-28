import { FoodMeal, FoodNutrients, FoodServing } from "./backend/models";

/** Translation keys of the meals Connect sets up; those of the user have a name of their own. */
const MEAL_NAMES: Record<string, string> = {
    BREAKFAST: "meal_breakfast",
    LUNCH: "meal_lunch",
    DINNER: "meal_dinner",
    SNACKS: "meal_snacks",
};

/** Most units of a food that can be logged. */
const MAX_AMOUNT = 10000;

export class FoodUtils {
    public static mealName(
        meal: Pick<FoodMeal, "name">,
        translate: (key: string) => string,
    ): string {
        const key = MEAL_NAMES[meal.name];
        return key ? translate(key) : meal.name;
    }

    /** The unit of `serving`, set apart from the amount when it starts with a number, like "2 × 100g". */
    public static unit(serving: FoodServing): string {
        return /^\d/.test(serving.unit) ? `× ${serving.unit}` : serving.unit;
    }

    /** The serving to suggest among `servings`: the one in grams or milliliters, if any. */
    public static defaultServing(servings: FoodServing[]): FoodServing {
        return (
            servings.find((s) => ["g", "ml"].includes(s.unit.toLowerCase())) ??
            servings[0]
        );
    }

    /** Units typed, with either decimal separator; undefined when not valid. */
    public static parseAmount(text: string): number | undefined {
        const amount = Number(text.trim().replace(",", "."));
        return text.trim() !== "" && amount > 0 && amount <= MAX_AMOUNT
            ? amount
            : undefined;
    }

    /** Units, like the grams, that `quantity` servings are, without the noise of the decimals. */
    public static amount(serving: FoodServing, quantity: number): number {
        return Math.round(quantity * serving.units * 100) / 100;
    }

    /** What `amount` units of `serving` have. */
    public static nutrients(
        serving: FoodServing,
        amount: number,
    ): FoodNutrients {
        const total = (value: number | null) =>
            value == null ? null : (value * amount) / serving.units;
        return {
            calories: total(serving.nutrients.calories),
            protein: total(serving.nutrients.protein),
            carbs: total(serving.nutrients.carbs),
            fat: total(serving.nutrients.fat),
        };
    }
}
