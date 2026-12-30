import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useFoodLists } from "@/hooks/useFoodLists";
import { FoodDay, FoodMeal, LoggedFood } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { openableRow } from "@/utils/RowUtils";
import AddIcon from "@mui/icons-material/Add";
import { IconButton } from "@mui/material";
import { useContext, useState } from "react";
import { FavoriteButton } from "./FavoriteButton";
import { MealActionsMenu } from "./menus/MealActionsMenu";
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
    // Before adding a food, so they are ready then
    const { recent, lists, setFavorite, reloadFavorites, reloadLibrary } =
        useFoodLists(date, meals);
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
                        <IconButton
                            size="small"
                            title={translate("add_food")}
                            aria-label={translate("add_food")}
                            onClick={() => setAdding(meal)}
                        >
                            <AddIcon fontSize="small" />
                        </IconButton>
                        <MealActionsMenu
                            onCopyTo={
                                meal.foods.length > 0
                                    ? () =>
                                          setCopying({ meal, direction: "to" })
                                    : undefined
                            }
                            onCopyFrom={() =>
                                setCopying({ meal, direction: "from" })
                            }
                            onSave={
                                meal.foods.some((f) => f.food)
                                    ? () => setSaving(meal)
                                    : undefined
                            }
                        />
                    </header>
                    {meal.foods.map((food) => {
                        const name = food.name || translate("quick_calories");
                        const known = food.food;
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
                                {lists.favorites && (
                                    <span className="food-star">
                                        {known && (
                                            <FavoriteButton
                                                favorite={lists.favorites.foods.some(
                                                    (f) => f.id === known.id,
                                                )}
                                                onChange={(favorite) =>
                                                    setFavorite(
                                                        known,
                                                        {
                                                            serving:
                                                                known
                                                                    .servings[0]
                                                                    .id,
                                                            quantity:
                                                                food.quantity,
                                                        },
                                                        favorite,
                                                    )
                                                }
                                            />
                                        )}
                                    </span>
                                )}
                            </div>
                        );
                    })}
                </fieldset>
            ))}
            {adding && (
                <AddFoodModal
                    date={date}
                    meal={adding}
                    recent={recent?.get(adding.id)}
                    lists={lists}
                    onCreated={reloadLibrary}
                    onClose={() => {
                        setAdding(undefined);
                        // They can be changed there too
                        reloadFavorites();
                    }}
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
                    onSaved={reloadLibrary}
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
