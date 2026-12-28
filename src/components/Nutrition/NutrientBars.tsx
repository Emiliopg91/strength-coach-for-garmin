import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { FoodNutrients } from "@/utils/backend/models";
import { FoodUtils, MACROS } from "@/utils/FoodUtils";
import { useContext } from "react";

const NONE = "-";

type Props = {
    nutrients: FoodNutrients;
    goals: FoodNutrients;
};

/**
 * Calories and macronutrients of several foods, each with a bar towards its goal, the excess
 * hatched. Without goals for the macronutrients, a single bar tells how the calories are split among them.
 */
export function NutrientBars({ nutrients, goals }: Props) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const split = MACROS.every((key) => goals[key] == null)
        ? FoodUtils.energySplit(nutrients)
        : undefined;

    const nutrient = (key: keyof FoodNutrients, unit: string) => {
        const goal = goals[key];
        const eaten = nutrients[key];
        const progress =
            goal == null ? undefined : FoodUtils.progress(eaten, goal);
        const known = eaten != null || goal != null;
        return (
            <div key={key} className={`nutrient nutrient-${key}`}>
                {key !== "calories" && (
                    <span className="nutrient-name">{translate(key)}</span>
                )}
                <span className="nutrient-value">
                    <strong>
                        {known ? formatNumber(eaten ?? 0, 0) : NONE}
                    </strong>
                    {goal != null && ` / ${formatNumber(goal, 0)}`}
                    {known && ` ${unit}`}
                </span>
                {progress && (
                    <span className="nutrient-bar">
                        <span style={{ width: `${progress.within}%` }} />
                        {progress.excess > 0 && (
                            <span
                                className="nutrient-excess"
                                style={{ width: `${progress.excess}%` }}
                            />
                        )}
                    </span>
                )}
            </div>
        );
    };

    return (
        <div className="nutrient-bars">
            {nutrient("calories", "kcal")}
            {MACROS.map((key) => nutrient(key, "g"))}
            {split && (
                <span className="nutrient-bar nutrient-split">
                    {MACROS.map((key) => (
                        <span
                            key={key}
                            className={`nutrient-${key}`}
                            title={`${translate(key)}: ${formatNumber(split[key], 0)} %`}
                            style={{ width: `${split[key]}%` }}
                        />
                    ))}
                </span>
            )}
        </div>
    );
}
