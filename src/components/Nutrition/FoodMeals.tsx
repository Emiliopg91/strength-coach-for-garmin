import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { FoodDay, FoodMeal, LoggedFood } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { openableRow } from "@/utils/RowUtils";
import AddIcon from "@mui/icons-material/Add";
import { IconButton } from "@mui/material";
import { useContext, useState } from "react";
import { AddFoodModal } from "./modals/AddFoodModal";
import { LoggedFoodModal } from "./modals/LoggedFoodModal";
import { NutrientBars } from "./NutrientBars";
import { Nutrients } from "./Nutrients";

type Props = {
    /** Local midnight of the day, Unix seconds */
    date: number;
    meals: FoodMeal[];
    /** The food logged changed, with the day as it is left if known */
    onChanged: (day?: FoodDay | null) => void;
};

/** The meals of a day with the food logged in Connect, to log more, change it or delete it. */
export function FoodMeals({ date, meals, onChanged }: Props) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const [adding, setAdding] = useState<FoodMeal>();
    const [editing, setEditing] = useState<LoggedFood>();

    const amount = ({ serving, quantity }: LoggedFood) =>
        serving &&
        `${formatNumber(FoodUtils.amount(serving, quantity), 2, 0)} ${FoodUtils.unit(serving)}`;

    return (
        <>
            {meals.map((meal) => (
                <fieldset
                    key={meal.id}
                    className="health-details-group food-meal"
                >
                    <legend>{FoodUtils.mealName(meal, translate)}</legend>
                    <header className="food-meal-header">
                        {(meal.foods.length > 0 ||
                            Object.values(meal.goals).some(
                                (goal) => goal != null,
                            )) && (
                            <NutrientBars
                                nutrients={meal.nutrients}
                                goals={meal.goals}
                            />
                        )}
                        <IconButton
                            size="small"
                            title={translate("add_food")}
                            aria-label={translate("add_food")}
                            onClick={() => setAdding(meal)}
                        >
                            <AddIcon fontSize="small" />
                        </IconButton>
                    </header>
                    {meal.foods.map((food) => {
                        const name = food.name || translate("quick_calories");
                        const eaten = amount(food) ?? undefined;
                        return (
                            <div
                                key={food.logId}
                                role="button"
                                className="food-row"
                                {...openableRow(() => setEditing(food))}
                            >
                                <span
                                    className="food-name"
                                    // Whole, as it is cut when it doesn't fit
                                    title={[name, food.brand]
                                        .filter(Boolean)
                                        .join(" · ")}
                                >
                                    {name}
                                    {food.brand && <small>{food.brand}</small>}
                                </span>
                                <span className="food-amount" title={eaten}>
                                    {eaten}
                                </span>
                                <Nutrients nutrients={food.nutrients} />
                            </div>
                        );
                    })}
                </fieldset>
            ))}
            {adding && (
                <AddFoodModal
                    date={date}
                    meal={adding}
                    onClose={() => setAdding(undefined)}
                    onAdded={onChanged}
                />
            )}
            {editing && (
                <LoggedFoodModal
                    date={date}
                    food={editing}
                    onClose={() => setEditing(undefined)}
                    onChanged={onChanged}
                />
            )}
        </>
    );
}
