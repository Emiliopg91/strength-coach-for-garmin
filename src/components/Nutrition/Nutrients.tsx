import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { FoodNutrients } from "@/utils/backend/models";
import { useContext } from "react";

const NONE = "-";

type Props = {
    nutrients: FoodNutrients;
    /** Shown after each value, those there are */
    goals?: FoodNutrients;
};

/** Calories and macronutrients of some food, on a line. */
export function Nutrients({ nutrients, goals }: Props) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const value = (key: keyof FoodNutrients, unit: string) => {
        const goal = goals?.[key];
        const eaten = nutrients[key];
        if (goal == null) {
            return eaten == null ? NONE : `${formatNumber(eaten, 0)} ${unit}`;
        }
        return `${formatNumber(eaten ?? 0, 0)} / ${formatNumber(goal, 0)} ${unit}`;
    };

    return (
        <span className="food-nutrients">
            <span>{value("calories", "kcal")}</span>
            {(["protein", "carbs", "fat"] as const).map((key) => (
                <span key={key} title={translate(key)}>
                    {translate(key).charAt(0)} {value(key, "g")}
                </span>
            ))}
        </span>
    );
}
