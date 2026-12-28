import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { FoodNutrients } from "@/utils/backend/models";
import { MACROS } from "@/utils/FoodUtils";
import { useContext } from "react";

const NONE = "-";

type Props = {
    nutrients: FoodNutrients;
};

/** Calories and macronutrients of some food, on a line. */
export function Nutrients({ nutrients }: Props) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const value = (key: keyof FoodNutrients, unit: string) => {
        const eaten = nutrients[key];
        return eaten == null ? NONE : `${formatNumber(eaten, 0)} ${unit}`;
    };

    return (
        <span className="food-nutrients">
            <span className="food-calories">{value("calories", "kcal")}</span>
            {MACROS.map((key) => (
                <span key={key} title={translate(key)}>
                    <b className={`nutrient-${key}`}>
                        {translate(key).charAt(0)}
                    </b>{" "}
                    {value(key, "g")}
                </span>
            ))}
        </span>
    );
}
