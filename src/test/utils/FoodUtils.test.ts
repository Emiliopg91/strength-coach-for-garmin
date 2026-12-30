import { Food, FoodPortion, FoodServing } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { describe, expect, it } from "vitest";

const serving = (unit: string, units: number): FoodServing => ({
    id: unit,
    unit,
    units,
    nutrients: { calories: 111, protein: 22, carbs: 0, fat: null },
});

describe("FoodUtils", () => {
    it("suggests the serving in grams or milliliters", () => {
        const spoon = serving("cucharada", 1);
        const grams = serving("g", 100);
        expect(FoodUtils.defaultServing([spoon, grams])).toBe(grams);
        expect(FoodUtils.defaultServing([spoon])).toBe(spoon);
    });

    it("suggests the last portion only of the favorites", () => {
        const food = (id: string, last: FoodPortion | null = null): Food => ({
            id,
            name: id,
            brand: null,
            source: "FATSECRET",
            region: null,
            language: null,
            servings: [serving("g", 100)],
            last,
        });
        const last = { serving: "g", quantity: 1.5 };
        const favorites = [
            food("a", last),
            food("b"),
            food("c", { serving: "cucharada", quantity: 2 }),
        ];
        expect(FoodUtils.lastPortion(food("a"), favorites)).toEqual(last);
        for (const id of ["b", "c", "d"]) {
            expect(FoodUtils.lastPortion(food(id), favorites)).toBeUndefined();
        }
        expect(FoodUtils.lastPortion(food("a"), undefined)).toBeUndefined();
    });

    it("parses the servings with either decimal separator", () => {
        const grams = serving("g", 100);
        expect(FoodUtils.parseQuantity("0,5", grams)).toBe(0.5);
        expect(FoodUtils.parseQuantity(" 100 ", grams)).toBe(100);
        for (const text of ["", " ", "0", "-1", "a", "101"]) {
            expect(FoodUtils.parseQuantity(text, grams)).toBeUndefined();
        }
    });

    it("measures the servings in grams or milliliters", () => {
        const hundred = { amount: 100, unit: "g" };
        expect(FoodUtils.measure(serving("g", 100))).toEqual(hundred);
        expect(FoodUtils.measure(serving("100g", 1))).toEqual(hundred);
        expect(FoodUtils.measure(serving("ración", 1))).toBeUndefined();
    });

    it("names the servings", () => {
        const name = (unit: string, units: number) =>
            FoodUtils.servingName(serving(unit, units), String, String);
        expect(name("g", 100)).toBe("100 g");
        expect(name("100g", 1)).toBe("100g");
        expect(name("100g", 2)).toBe("2 × 100g");
        expect(name("ración", 1)).toBe("1 ración");
        expect(name("SERVING", 1)).toBe("1 food_serving_unit");
    });

    it("tells what a serving of a recipe has", () => {
        const food = {
            id: "1",
            name: "Avena",
            brand: null,
            source: "FATSECRET",
            region: null,
            language: null,
            last: null,
            servings: [serving("taza", 1), serving("g", 100)],
        };
        const ingredients = [
            { food, serving: "g", quantity: 2 },
            { food, serving: "taza", quantity: 1 },
        ];
        expect(FoodUtils.recipeNutrients(ingredients, 3)).toEqual({
            calories: 111,
            protein: 22,
            carbs: 0,
            fat: null,
        });
    });

    it("tells the units of some servings", () => {
        expect(FoodUtils.amount(serving("g", 100), 0.6)).toBe(60);
        expect(FoodUtils.amount(serving("100g", 1), 1.333)).toBe(1.33);
    });

    it("tells the progress towards a goal, with the excess apart", () => {
        const bar = (within: number, excess: number) => ({ within, excess });
        expect(FoodUtils.progress(45, 50)).toEqual(bar(90, 0));
        expect(FoodUtils.progress(50, 50)).toEqual(bar(100, 0));
        expect(FoodUtils.progress(200, 150)).toEqual(bar(75, 25));
        expect(FoodUtils.progress(null, 50)).toEqual(bar(0, 0));
        expect(FoodUtils.progress(10, 0)).toEqual(bar(0, 100));
        expect(FoodUtils.progress(0, 0)).toEqual(bar(0, 0));
    });

    it("splits the calories among the macronutrients", () => {
        const grams = { calories: null, protein: 25, carbs: 52.5, fat: 10 };
        expect(FoodUtils.energySplit(grams)).toEqual({
            protein: 25,
            carbs: 52.5,
            fat: 22.5,
        });
        expect(
            FoodUtils.energySplit({
                calories: 90,
                protein: null,
                carbs: 0,
                fat: null,
            }),
        ).toBeUndefined();
    });

    it("scales the nutrients, leaving out the unknown ones", () => {
        expect(FoodUtils.nutrients(serving("g", 100), 2)).toEqual({
            calories: 222,
            protein: 44,
            carbs: 0,
            fat: null,
        });
    });

    it("sets apart the units that start with a number", () => {
        expect(FoodUtils.unit(serving("100g", 1), String)).toBe("× 100g");
        expect(FoodUtils.unit(serving("g", 100), String)).toBe("g");
    });

    it("translates only the meals of Connect", () => {
        const translate = (key: string) => `t:${key}`;
        expect(FoodUtils.mealName({ name: "LUNCH" }, translate)).toBe(
            "t:meal_lunch",
        );
        expect(FoodUtils.mealName({ name: "Merienda" }, translate)).toBe(
            "Merienda",
        );
    });

    it("works out the calories of a quick add unless typed", () => {
        const form = { calories: "", protein: "10", carbs: "20,5", fat: "" };
        expect(FoodUtils.parseQuickAdd(form)).toEqual({
            calories: 122,
            protein: 10,
            carbs: 20.5,
            fat: null,
        });
        expect(
            FoodUtils.parseQuickAdd({ ...form, calories: "300" }).calories,
        ).toBe(300);
        const empty = { calories: "", protein: "", carbs: "", fat: "" };
        expect(FoodUtils.parseQuickAdd(empty).calories).toBeUndefined();
        for (const text of ["0", "-5", "abc", "10001"]) {
            expect(
                FoodUtils.parseQuickAdd({ ...form, calories: text }).calories,
            ).toBeUndefined();
        }
        for (const text of ["-1", "abc", "10001"]) {
            expect(
                FoodUtils.parseQuickAdd({ ...form, protein: text }).protein,
            ).toBeUndefined();
        }
    });

    it("adds up what several foods have, leaving out what none tells", () => {
        const food = (calories: number | null, protein: number | null) => ({
            calories,
            protein,
            carbs: null,
            fat: null,
        });
        expect(FoodUtils.sum([food(100, null), food(50, 7)])).toEqual(
            food(150, 7),
        );
        expect(FoodUtils.sum([])).toEqual(food(null, null));
    });

    it("reads the nutrients of a food, with the calories of the macros unless typed", () => {
        const form = { protein: "10", carbs: "", fat: "1,5", calories: "" };
        expect(FoodUtils.parseFoodNutrients(form)).toEqual({
            protein: 10,
            carbs: null,
            fat: 1.5,
            calories: 54,
        });
        expect(
            FoodUtils.parseFoodNutrients({ ...form, calories: "52,5" })
                .calories,
        ).toBe(52.5);
        const water = { protein: "", carbs: "", fat: "", calories: "0" };
        expect(FoodUtils.parseFoodNutrients(water).calories).toBe(0);
        // Nothing to work them out from
        expect(
            FoodUtils.parseFoodNutrients({ ...water, calories: "" }).calories,
        ).toBeUndefined();
        expect(
            FoodUtils.parseFoodNutrients({ ...form, fat: "a" }).fat,
        ).toBeUndefined();
    });

    it("reads the rest of nutrients, within what fits in their unit", () => {
        const other = FoodUtils.parseOtherNutrients({
            fiber: "2,5",
            sodium: "38000",
        });
        expect(other).toMatchObject({ fiber: 2.5, sodium: 38000, iron: null });
        expect(FoodUtils.parseOtherNutrients({ fiber: "38000" })).toBe(
            undefined,
        );
        expect(FoodUtils.parseOtherNutrients({ iron: "-1" })).toBe(undefined);
    });

    it("suggests grams for a new food", () => {
        expect(FoodUtils.defaultUnit(["oz", "G"])).toBe("G");
        expect(FoodUtils.defaultUnit(["oz"])).toBe("oz");
        expect(FoodUtils.defaultUnit([])).toBe("");
    });

    it("makes a meal of what was logged, without the calories of no food", () => {
        const serving = {
            id: "s1",
            unit: "g",
            units: 100,
            nutrients: { calories: 200, protein: 10, carbs: null, fat: null },
        };
        const food = {
            id: "a",
            name: "a",
            brand: null,
            source: "GARMIN",
            region: null,
            language: null,
            servings: [serving],
            last: null,
        };
        const logged = {
            logId: "1",
            name: "a",
            brand: null,
            quantity: 0.5,
            serving,
            food,
            nutrients: serving.nutrients,
        };
        const portions = FoodUtils.loggedPortions([
            logged,
            { ...logged, logId: "2", serving: null, food: null },
        ]);
        expect(portions).toEqual([{ food, serving: "s1", quantity: 0.5 }]);
        expect(
            FoodUtils.mealNutrients([...portions, ...portions]),
        ).toMatchObject({ calories: 200, protein: 10, fat: null });
    });

    it("shows the servings without the noise of the decimals", () => {
        expect(FoodUtils.quantityText(0.8700000047683716)).toBe("0.87");
        expect(FoodUtils.quantityText(1)).toBe("1");
    });

    it("sorts by name, whatever the case and the accents", () => {
        const items = ["Vuna", "avena", "Ñoquis", "Óleo", "Nata", "pan"];
        expect(
            FoodUtils.byName(items.map((name) => ({ name }))).map(
                (i) => i.name,
            ),
        ).toEqual(["avena", "Nata", "Ñoquis", "Óleo", "pan", "Vuna"]);
    });

    it("marks and unmarks a favorite food, keeping the meals", () => {
        const food = (id: string): Food => ({
            id,
            name: id,
            brand: null,
            source: "FATSECRET",
            region: null,
            language: null,
            servings: [serving("g", 100)],
            last: null,
        });
        const known = { foods: [food("a"), food("b")], meals: [] };
        const marked = FoodUtils.withFavoriteFood(known, food("b"), true);
        expect(marked.foods.map((f) => f.id)).toEqual(["b", "a"]);
        expect(
            FoodUtils.withFavoriteFood(marked, food("b"), false).foods,
        ).toEqual([food("a")]);
        expect(FoodUtils.withFavoriteFood(undefined, food("a"), true)).toEqual({
            foods: [food("a")],
            meals: [],
        });
    });

    it("marks and unmarks a favorite meal", () => {
        const meal = (id: number) => ({ id, name: `${id}`, foods: null });
        const marked = FoodUtils.withFavoriteMeal([meal(1)], meal(2), true);
        expect(marked.map((m) => m.id)).toEqual([2, 1]);
        // Once
        expect(FoodUtils.withFavoriteMeal(marked, meal(2), true)).toEqual(
            marked,
        );
        expect(FoodUtils.withFavoriteMeal(marked, meal(2), false)).toEqual([
            meal(1),
        ]);
        expect(FoodUtils.withFavoriteMeal(undefined, meal(1), true)).toEqual([
            meal(1),
        ]);
    });
});
