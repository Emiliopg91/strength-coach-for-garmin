import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { FoodDay, FoodMeal, LoggedFood } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { openableRow } from "@/utils/RowUtils";
import AddIcon from "@mui/icons-material/Add";
import BookmarkAddIcon from "@mui/icons-material/BookmarkAdd";
import ContentCopyIcon from "@mui/icons-material/ContentCopy";
import ContentPasteIcon from "@mui/icons-material/ContentPaste";
import { IconButton } from "@mui/material";
import { useContext, useState } from "react";
import { AddFoodModal } from "./modals/AddFoodModal";
import { CopyFoodModal } from "./modals/CopyFoodModal";
import { CustomMealModal } from "./modals/CustomMealModal";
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

/** The meals of a day with the food logged in Connect, to log more, copy it, change it or delete it. */
export function FoodMeals({ date, meals, onChanged }: Props) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const [adding, setAdding] = useState<FoodMeal>();
    const [editing, setEditing] = useState<LoggedFood>();
    const [copying, setCopying] = useState<{
        meal: FoodMeal;
        direction: "to" | "from";
    }>();

    const [saving, setSaving] = useState<FoodMeal>();

    const amount = ({ serving, quantity }: LoggedFood) =>
        serving &&
        FoodUtils.amountText(serving, quantity, formatNumber, translate);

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
                        {meal.foods.length > 0 && (
                            <IconButton
                                size="small"
                                title={translate("copy_food_to")}
                                aria-label={translate("copy_food_to")}
                                onClick={() =>
                                    setCopying({ meal, direction: "to" })
                                }
                            >
                                <ContentCopyIcon fontSize="small" />
                            </IconButton>
                        )}
                        {meal.foods.some((f) => f.food) && (
                            <IconButton
                                size="small"
                                title={translate("save_as_custom_meal")}
                                aria-label={translate("save_as_custom_meal")}
                                onClick={() => setSaving(meal)}
                            >
                                <BookmarkAddIcon fontSize="small" />
                            </IconButton>
                        )}
                        <IconButton
                            size="small"
                            title={translate("copy_food_from")}
                            aria-label={translate("copy_food_from")}
                            onClick={() =>
                                setCopying({ meal, direction: "from" })
                            }
                        >
                            <ContentPasteIcon fontSize="small" />
                        </IconButton>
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
            {saving && (
                <CustomMealModal
                    meal={{
                        id: null,
                        name: "",
                        foods: FoodUtils.loggedPortions(saving.foods),
                    }}
                    hint={
                        saving.foods.some((f) => !f.food)
                            ? translate("quick_calories_left_out")
                            : undefined
                    }
                    onClose={() => setSaving(undefined)}
                />
            )}
            {copying && (
                <CopyFoodModal
                    date={date}
                    meal={copying.meal}
                    direction={copying.direction}
                    onClose={() => setCopying(undefined)}
                    onChanged={onChanged}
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
