import { CustomMealSummary } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { openableRow } from "@/utils/RowUtils";
import { ReactNode } from "react";
import { Nutrients } from "./Nutrients";

/** The meals of the user by name, to choose one. */
export function CustomMealRows({
    meals,
    onSelect,
    action,
}: {
    meals: CustomMealSummary[];
    /** Without it, they are only shown */
    onSelect?: (meal: CustomMealSummary) => void;
    /** What else can be done with each one */
    action?: (meal: CustomMealSummary) => ReactNode;
}) {
    return (
        <section>
            {FoodUtils.byName(meals).map((meal) => (
                <div
                    key={meal.id}
                    className="food-row"
                    {...(onSelect && {
                        role: "button",
                        ...openableRow(() => onSelect(meal)),
                    })}
                >
                    <span className="food-name">
                        {meal.name}
                        <small>
                            {meal.foods?.map((f) => f.food.name).join(", ")}
                        </small>
                    </span>
                    {meal.foods && (
                        <Nutrients
                            nutrients={FoodUtils.mealNutrients(meal.foods)}
                        />
                    )}
                    {action?.(meal)}
                </div>
            ))}
        </section>
    );
}
