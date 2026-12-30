import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { CustomMeal, RecipeIngredient } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { Button, Checkbox } from "@mui/material";
import { useContext, useState } from "react";
import { Nutrients } from "./Nutrients";

type Props = {
    meal: CustomMeal;
    onBack: () => void;
    /** With the foods to log */
    onAdd: (foods: RecipeIngredient[]) => void;
};

/** The foods of a meal of the user, all to be logged unless unticked. */
export function CustomMealReview({ meal, onBack, onAdd }: Props) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    // By position, as the same food may be twice
    const [excluded, setExcluded] = useState<ReadonlySet<number>>(new Set());
    const selected = meal.foods.filter((_, i) => !excluded.has(i));
    const toggle = (index: number) => {
        const next = new Set(excluded);
        if (!next.delete(index)) {
            next.add(index);
        }
        setExcluded(next);
    };

    return (
        <div className="dialog-fields">
            <strong>{meal.name}</strong>
            <div>
                {meal.foods.map((item, index) => (
                    <label key={index} className="food-row food-choice">
                        <Checkbox
                            size="small"
                            checked={!excluded.has(index)}
                            onChange={() => toggle(index)}
                        />
                        <span className="food-name">
                            {item.food.name}
                            {item.food.brand && (
                                <small>{item.food.brand}</small>
                            )}
                        </span>
                        <span className="food-amount">
                            {FoodUtils.amountText(
                                FoodUtils.ingredientServing(item),
                                item.quantity,
                                formatNumber,
                                translate,
                            )}
                        </span>
                    </label>
                ))}
                <div className="food-row">
                    <Nutrients nutrients={FoodUtils.mealNutrients(selected)} />
                </div>
            </div>
            <div className="food-actions">
                <Button onClick={onBack}>{translate("cancel")}</Button>
                <Button
                    variant="contained"
                    disabled={selected.length === 0}
                    onClick={() => onAdd(selected)}
                >
                    {translate("add")}
                </Button>
            </div>
        </div>
    );
}
