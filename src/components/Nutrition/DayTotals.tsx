import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { FoodNutrients } from "@/utils/backend/models";
import { MACROS } from "@/utils/FoodUtils";
import { HealthUtils } from "@/utils/HealthUtils";
import { NutritionDay } from "@/utils/NutritionUtils";
import EditIcon from "@mui/icons-material/Edit";
import { IconButton } from "@mui/material";
import { useContext, useState } from "react";
import { MacrosForm } from "./modals/MacrosForm";
import { NutrientBars } from "./NutrientBars";

const NONE = "-";
const NO_GOALS: FoodNutrients = {
    calories: null,
    protein: null,
    carbs: null,
    fat: null,
};

type Props = {
    day: NutritionDay;
    /** Those of Connect, if known */
    goals?: FoodNutrients;
    /** Shown at the end */
    hint?: string;
    /** The macros of the day were saved */
    onSaved: () => void;
};

/** What was eaten on a day against its goals, with the macronutrients to change, and what was burned. */
export function DayTotals({ day, goals = NO_GOALS, hint, onSaved }: Props) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const [editing, setEditing] = useState(false);
    const hasMacros = MACROS.some((key) => day[key] != null);
    const value = (v: number | null) =>
        v == null ? NONE : `${formatNumber(v, 0)} kcal`;
    const balance = HealthUtils.calorieBalance(day);

    return (
        <fieldset className="health-details-group">
            <legend>{translate("day_total")}</legend>
            <header className="food-meal-header day-totals">
                <NutrientBars
                    nutrients={{
                        calories: day.caloriesConsumed,
                        protein: day.protein,
                        carbs: day.carbs,
                        fat: day.fat,
                    }}
                    goals={goals}
                />
                {hasMacros && (
                    <IconButton
                        size="small"
                        title={translate("edit_macros")}
                        aria-label={translate("edit_macros")}
                        aria-expanded={editing}
                        onClick={() => setEditing(!editing)}
                    >
                        <EditIcon fontSize="small" />
                    </IconButton>
                )}
            </header>
            {/* Without macros there is nothing to show but the fields to enter them */}
            {(editing || !hasMacros) && (
                <MacrosForm
                    // Starts over when the food logged changes them
                    key={`${day.protein}-${day.carbs}-${day.fat}`}
                    day={day}
                    onSaved={onSaved}
                />
            )}
            <div className="day-burned">
                <span>
                    {translate("active_calories")}: {value(day.caloriesActive)}
                </span>
                <span>
                    {translate("total_calories")}: {value(day.caloriesTotal)}
                </span>
                <span>
                    {translate("calorie_balance")}:{" "}
                    <strong>
                        {balance === undefined
                            ? NONE
                            : `${balance > 0 ? "+" : balance < 0 ? "−" : ""}${value(Math.abs(balance))}`}
                    </strong>
                </span>
            </div>
            {hint && <p className="food-meals-hint">{hint}</p>}
        </fieldset>
    );
}
