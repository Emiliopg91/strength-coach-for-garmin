import {
    CustomMealSummary,
    Favorites,
    Food,
    FoodMeal,
    FoodNutrients,
    FoodPortion,
    FoodServing,
    LoggedFood,
    OtherNutrients,
    RecipeIngredient,
} from "./backend/models";

/** Translation keys of the meals Connect sets up; those of the user have a name of their own. */
const MEAL_NAMES: Record<string, string> = {
    BREAKFAST: "meal_breakfast",
    LUNCH: "meal_lunch",
    DINNER: "meal_dinner",
    SNACKS: "meal_snacks",
};

/** The macronutrients, in the order they are shown. */
export const MACROS = ["protein", "carbs", "fat"] as const;

/** Calories of a gram of each macronutrient. */
const KCAL_PER_GRAM = { protein: 4, carbs: 4, fat: 9 };

/** Unit Connect gives to the servings of a recipe. */
const RECIPE_UNIT = "SERVING";

/** Most units of a food that can be logged. */
const MAX_AMOUNT = 10000;

/** Most of a nutrient a serving can have, when measured in milligrams or micrograms. */
const MAX_MILLIGRAMS = 1000000;

/** What a food has besides its calories and macronutrients, with the translation key of its name. */
export const OTHER_NUTRIENTS: {
    key: keyof OtherNutrients;
    label: string;
    unit: "g" | "mg" | "µg";
}[] = [
    { key: "fiber", label: "fiber", unit: "g" },
    { key: "sugar", label: "sugar", unit: "g" },
    { key: "addedSugars", label: "added_sugars", unit: "g" },
    { key: "saturatedFat", label: "saturated_fat", unit: "g" },
    { key: "monounsaturatedFat", label: "monounsaturated_fat", unit: "g" },
    { key: "polyunsaturatedFat", label: "polyunsaturated_fat", unit: "g" },
    { key: "transFat", label: "trans_fat", unit: "g" },
    { key: "cholesterol", label: "cholesterol", unit: "mg" },
    { key: "sodium", label: "sodium", unit: "mg" },
    { key: "potassium", label: "potassium", unit: "mg" },
    { key: "calcium", label: "calcium", unit: "mg" },
    { key: "iron", label: "iron", unit: "mg" },
    { key: "vitaminA", label: "vitamin_a", unit: "µg" },
    { key: "vitaminC", label: "vitamin_c", unit: "mg" },
    { key: "vitaminD", label: "vitamin_d", unit: "µg" },
];

export class FoodUtils {
    public static mealName(
        meal: Pick<FoodMeal, "name">,
        translate: (key: string) => string,
    ): string {
        const key = MEAL_NAMES[meal.name];
        return key ? translate(key) : meal.name;
    }

    /** The unit of `serving`, set apart from the amount when it starts with a number, like "2 × 100g". */
    public static unit(
        serving: Pick<FoodServing, "unit">,
        translate: (key: string) => string,
    ): string {
        if (serving.unit === RECIPE_UNIT) {
            return translate("food_serving_unit");
        }
        return /^\d/.test(serving.unit) ? `× ${serving.unit}` : serving.unit;
    }

    /** The serving to suggest among `servings`: the one in grams or milliliters, if any. */
    public static defaultServing(servings: FoodServing[]): FoodServing {
        return (
            servings.find((s) => ["g", "ml"].includes(s.unit.toLowerCase())) ??
            servings[0]
        );
    }

    /** The portion of `food` to suggest, the one last logged, if it's one of the `favorites`. */
    public static lastPortion(
        food: Food,
        favorites: Food[] | undefined,
    ): FoodPortion | undefined {
        const last = favorites?.find((f) => f.id === food.id)?.last;
        return last && food.servings.some((s) => s.id === last.serving)
            ? last
            : undefined;
    }

    /** `items` in alphabetical order, with the accented letters in their place. */
    public static byName<T extends { name: string }>(items: T[]): T[] {
        return items.toSorted((a, b) => a.name.localeCompare(b.name));
    }

    /** The `favorites` with `food` marked as one of them, or without it. */
    public static withFavoriteFood(
        favorites: Favorites | undefined,
        food: Food,
        favorite: boolean,
    ): Favorites {
        const others = (favorites?.foods ?? []).filter((f) => f.id !== food.id);
        return {
            meals: favorites?.meals ?? [],
            foods: favorite ? [food, ...others] : others,
        };
    }

    /** The `favorites` with `meal` marked as one of them, or without it. */
    public static withFavoriteMeal(
        favorites: CustomMealSummary[] | undefined,
        meal: CustomMealSummary,
        favorite: boolean,
    ): CustomMealSummary[] {
        const others = (favorites ?? []).filter((m) => m.id !== meal.id);
        return favorite ? [meal, ...others] : others;
    }

    /** `serving` as shown to choose it, like "100 g", "100g" or "1 cucharada". */
    public static servingName(
        serving: FoodServing,
        formatNumber: (value: number, max: number, min: number) => string,
        translate: (key: string) => string,
    ): string {
        return serving.units === 1 && /^\d/.test(serving.unit)
            ? serving.unit
            : `${formatNumber(serving.units, 2, 0)} ${FoodUtils.unit(serving, translate)}`;
    }

    /** What `quantity` servings are, like "50 g" or "2 × 100g". */
    public static amountText(
        serving: FoodServing,
        quantity: number,
        formatNumber: (value: number, max: number, min: number) => string,
        translate: (key: string) => string,
    ): string {
        return `${formatNumber(FoodUtils.amount(serving, quantity), 2, 0)} ${FoodUtils.unit(serving, translate)}`;
    }

    /** Grams or milliliters of `serving`, whether its unit is "g" or "100g"; undefined if unknown. */
    public static measure(
        serving: FoodServing,
    ): { amount: number; unit: string } | undefined {
        const match = /^(\d+(?:[.,]\d+)?)?\s*(g|ml)$/i.exec(
            serving.unit.trim(),
        );
        return match
            ? {
                  amount:
                      serving.units *
                      Number((match[1] ?? "1").replace(",", ".")),
                  unit: match[2].toLowerCase(),
              }
            : undefined;
    }

    /** `quantity` servings as typed, without the noise of the decimals Connect adds (0.8700000047683716). */
    public static quantityText(quantity: number): string {
        return String(Math.round(quantity * 10000) / 10000);
    }

    /** Servings typed, with either decimal separator; undefined when not valid. */
    public static parseQuantity(
        text: string,
        serving: FoodServing,
    ): number | undefined {
        const quantity = FoodUtils.parsePositive(text);
        return quantity !== undefined && quantity * serving.units <= MAX_AMOUNT
            ? quantity
            : undefined;
    }

    /** Number over zero typed, with either decimal separator; undefined when not valid. */
    public static parsePositive(text: string): number | undefined {
        const value = Number(text.trim().replace(",", "."));
        return value > 0 && Number.isFinite(value) ? value : undefined;
    }

    /** Units of a serving typed, with either decimal separator; undefined when not valid. */
    public static parseUnits(text: string): number | undefined {
        const units = FoodUtils.parsePositive(text);
        return units !== undefined && units <= MAX_AMOUNT ? units : undefined;
    }

    /** The unit to suggest among `units`: grams, if possible. */
    public static defaultUnit(units: string[]): string {
        return units.find((u) => u.toLowerCase() === "g") ?? units[0] ?? "";
    }

    /** What was typed of a nutrient: null if nothing, undefined when not valid. */
    private static parseNutrient(
        text: string,
        max = MAX_AMOUNT,
    ): number | null | undefined {
        if (text.trim() === "") {
            return null;
        }
        const value = Number(text.trim().replace(",", "."));
        return value >= 0 && value <= max ? value : undefined;
    }

    /**
     * What was typed of the nutrients of a food; undefined for each value not valid. Without calories, those of the
     * macronutrients, which may be left out: undefined if they all are.
     */
    public static parseFoodNutrients(
        form: Record<keyof FoodNutrients, string>,
    ): Record<keyof FoodNutrients, number | null | undefined> {
        const macros = {
            protein: FoodUtils.parseNutrient(form.protein),
            carbs: FoodUtils.parseNutrient(form.carbs),
            fat: FoodUtils.parseNutrient(form.fat),
        };
        const workedOut = MACROS.some((key) => macros[key] != null)
            ? Math.round(
                  MACROS.reduce(
                      (sum, key) =>
                          sum + (macros[key] ?? 0) * KCAL_PER_GRAM[key],
                      0,
                  ),
              )
            : undefined;
        const calories =
            form.calories.trim() === ""
                ? workedOut
                : FoodUtils.parseNutrient(form.calories);
        return {
            ...macros,
            calories:
                calories != null && calories <= MAX_AMOUNT
                    ? calories
                    : undefined,
        };
    }

    /** What was typed to add calories without a food, as {@link parseFoodNutrients}. */
    public static parseQuickAdd(
        form: Record<keyof FoodNutrients, string>,
    ): Record<keyof FoodNutrients, number | null | undefined> {
        const parsed = FoodUtils.parseFoodNutrients(form);
        // Connect wants them whole, and there has to be some
        const calories = Math.round(parsed.calories ?? 0);
        return { ...parsed, calories: calories > 0 ? calories : undefined };
    }

    /** What was typed of the nutrient `key`: null if nothing, undefined when not valid. */
    public static parseOtherNutrient(
        key: keyof OtherNutrients,
        text = "",
    ): number | null | undefined {
        const unit = OTHER_NUTRIENTS.find((n) => n.key === key)?.unit;
        return FoodUtils.parseNutrient(
            text,
            unit === "g" ? MAX_AMOUNT : MAX_MILLIGRAMS,
        );
    }

    /** What was typed of the rest of nutrients, undefined if any isn't valid. */
    public static parseOtherNutrients(
        form: Partial<Record<keyof OtherNutrients, string>>,
    ): OtherNutrients | undefined {
        const values: Partial<OtherNutrients> = {};
        for (const { key } of OTHER_NUTRIENTS) {
            const value = FoodUtils.parseOtherNutrient(key, form[key]);
            if (value === undefined) {
                return undefined;
            }
            values[key] = value;
        }
        return values as OtherNutrients;
    }

    /** Units, like the grams, that `quantity` servings are, without the noise of the decimals. */
    public static amount(serving: FoodServing, quantity: number): number {
        return Math.round(quantity * serving.units * 100) / 100;
    }

    /**
     * Percentages of a bar for what was eaten within `goal` and beyond it. The whole bar is the goal or,
     * once exceeded, all that was eaten.
     */
    public static progress(
        eaten: number | null,
        goal: number,
    ): { within: number; excess: number } {
        const total = Math.max(eaten ?? 0, goal);
        if (total <= 0) {
            return { within: 0, excess: 0 };
        }
        const within = (Math.min(eaten ?? 0, goal) / total) * 100;
        return { within, excess: (eaten ?? 0) > goal ? 100 - within : 0 };
    }

    /** Percentage of the calories of the macronutrients each one gives; undefined without any. */
    public static energySplit(
        nutrients: FoodNutrients,
    ): Record<(typeof MACROS)[number], number> | undefined {
        const kcal = (key: (typeof MACROS)[number]) =>
            (nutrients[key] ?? 0) * KCAL_PER_GRAM[key];
        const total = MACROS.reduce((sum, key) => sum + kcal(key), 0);
        const share = (key: (typeof MACROS)[number]) =>
            (kcal(key) / total) * 100;
        return total > 0
            ? {
                  protein: share("protein"),
                  carbs: share("carbs"),
                  fat: share("fat"),
              }
            : undefined;
    }

    /** What `quantity` servings have. */
    public static nutrients(
        serving: FoodServing,
        quantity: number,
    ): FoodNutrients {
        const total = (value: number | null) =>
            value == null ? null : value * quantity;
        return {
            calories: total(serving.nutrients.calories),
            protein: total(serving.nutrients.protein),
            carbs: total(serving.nutrients.carbs),
            fat: total(serving.nutrients.fat),
        };
    }

    /** The serving `ingredient` is measured in. */
    public static ingredientServing({
        food,
        serving,
    }: RecipeIngredient): FoodServing {
        return food.servings.find((s) => s.id === serving) ?? food.servings[0];
    }

    /** What each of the `servings` of a recipe has; null what no ingredient tells. */
    public static recipeNutrients(
        ingredients: RecipeIngredient[],
        servings: number,
    ): FoodNutrients {
        const total = FoodUtils.mealNutrients(ingredients);
        const share = (value: number | null) =>
            value == null ? null : value / servings;
        return {
            calories: share(total.calories),
            protein: share(total.protein),
            carbs: share(total.carbs),
            fat: share(total.fat),
        };
    }

    /** What some amounts of foods have together; null what none of them tells. */
    public static mealNutrients(foods: RecipeIngredient[]): FoodNutrients {
        return FoodUtils.sum(
            foods.map((item) =>
                FoodUtils.nutrients(
                    FoodUtils.ingredientServing(item),
                    item.quantity,
                ),
            ),
        );
    }

    /** What was logged as `foods`, to make a meal of the user of it: without the calories added without a food. */
    public static loggedPortions(foods: LoggedFood[]): RecipeIngredient[] {
        return foods.flatMap(({ food, quantity }) =>
            food ? [{ food, serving: food.servings[0].id, quantity }] : [],
        );
    }

    /** What several foods have together; null what none of them tells. */
    public static sum(foods: FoodNutrients[]): FoodNutrients {
        const total = (key: keyof FoodNutrients) => {
            const known = foods.flatMap((nutrients) => nutrients[key] ?? []);
            return known.length > 0
                ? known.reduce((sum, value) => sum + value, 0)
                : null;
        };
        return {
            calories: total("calories"),
            protein: total("protein"),
            carbs: total("carbs"),
            fat: total("fat"),
        };
    }
}
