import { DayDetailsModal } from "@/components/Health/modals/DayDetailsModal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useFoodDay } from "@/hooks/useFoodDay";
import { HealthUtils } from "@/utils/HealthUtils";
import { NutritionDay, NutritionUtils } from "@/utils/NutritionUtils";
import { useContext } from "react";
import { FoodMeals } from "../FoodMeals";
import { MacrosForm } from "./MacrosForm";

const NONE = "-";

type Props = {
    day: NutritionDay;
    onClose: () => void;
    /** The macros of the day were saved */
    onSaved: () => void;
};

/**
 * The calories and macronutrients of a day, these to be entered or changed, and its meals if the food
 * is logged in Connect.
 */
export function NutritionDetailsModal({ day, onClose, onSaved }: Props) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const value = (v: number | null, unit: string) =>
        v == null ? NONE : `${formatNumber(v, 0)}${unit}`;
    const [food, onFoodChanged] = useFoodDay(day.date);
    const caloriesGoal = food?.goals.calories;
    const balance = HealthUtils.calorieBalance(day);

    return (
        <DayDetailsModal
            size="md"
            date={day.date}
            note={NutritionUtils.note(day, translate)}
            onClose={onClose}
            groups={[
                {
                    title: "calories",
                    metrics: [
                        [
                            "consumed_calories",
                            caloriesGoal == null
                                ? value(day.caloriesConsumed, " kcal")
                                : `${value(day.caloriesConsumed, "")} / ${value(caloriesGoal, " kcal")}`,
                        ],
                        ["active_calories", value(day.caloriesActive, " kcal")],
                        ["total_calories", value(day.caloriesTotal, " kcal")],
                        [
                            "calorie_balance",
                            balance === undefined
                                ? NONE
                                : `${balance > 0 ? "+" : balance < 0 ? "−" : ""}${value(Math.abs(balance), " kcal")}`,
                        ],
                    ],
                },
                {
                    title: "macros",
                    metrics: [],
                    footer: (
                        <MacrosForm
                            // Starts over when the food logged changes them
                            key={`${day.protein}-${day.carbs}-${day.fat}`}
                            day={day}
                            goals={food?.goals}
                            onSaved={() => {
                                onSaved();
                                onClose();
                            }}
                        />
                    ),
                },
            ]}
        >
            {food && (
                <>
                    {day.macrosEntered && (
                        <p className="food-meals-hint">
                            {translate("macros_entered_meals")}
                        </p>
                    )}
                    <FoodMeals
                        date={day.date}
                        meals={food.meals}
                        onChanged={onFoodChanged}
                    />
                </>
            )}
        </DayDetailsModal>
    );
}
