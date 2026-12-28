import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { FoodNutrients, NutritionItem } from "@/utils/backend/models";
import { HealthUtils, Macros, MAX_MACRO } from "@/utils/HealthUtils";
import { Button, InputAdornment, TextField } from "@mui/material";
import { useContext, useState } from "react";
import { textWidth } from "@/components/Fields/textWidth";
import "@/styles/Fields/Fields.css";

const MACROS = ["protein", "carbs", "fat"] as const;

type Props = {
    day: NutritionItem;
    /** Grams to eat that day, shown after each value, those there are */
    goals?: FoodNutrients;
    onSaved: () => void;
};

/** The macronutrients eaten on a day, to enter or change them. */
export function MacrosForm({ day, goals, onSaved }: Props) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [form, setForm] = useState(() => ({
        protein: String(day.protein ?? ""),
        carbs: String(day.carbs ?? ""),
        fat: String(day.fat ?? ""),
    }));

    const isInvalid = (key: keyof Macros) =>
        HealthUtils.parseMacro(form[key]) === undefined;
    const macros: Macros = {
        protein: HealthUtils.parseMacro(form.protein) ?? null,
        carbs: HealthUtils.parseMacro(form.carbs) ?? null,
        fat: HealthUtils.parseMacro(form.fat) ?? null,
    };
    const canSave =
        !MACROS.some(isInvalid) &&
        MACROS.some((key) => macros[key] !== day[key]);

    const onSave = () => {
        withLoading(
            BackendClient.saveMacros(
                day.date,
                macros.protein,
                macros.carbs,
                macros.fat,
            ),
        ).then(onSaved);
    };

    return (
        <div className="nutrition-macros">
            <div className="nutrition-macros-fields">
                {MACROS.map((key) => (
                    <TextField
                        key={key}
                        label={`${translate(key)} (g)`}
                        error={isInvalid(key)}
                        type="number"
                        size="small"
                        className={
                            goals?.[key] != null
                                ? "centered-field reference-field"
                                : undefined
                        }
                        value={form[key]}
                        slotProps={{
                            htmlInput: {
                                className: "no-spinner",
                                inputMode: "numeric",
                                min: 0,
                                max: MAX_MACRO,
                                step: 1,
                                style:
                                    goals?.[key] != null
                                        ? { width: textWidth(form[key]) }
                                        : undefined,
                            },
                            input: {
                                endAdornment: goals?.[key] != null && (
                                    <InputAdornment position="end">
                                        {`/${formatNumber(goals[key], 0)}`}
                                    </InputAdornment>
                                ),
                            },
                            inputLabel: {
                                // An empty field would otherwise draw the label over the goal
                                shrink: goals?.[key] != null ? true : undefined,
                            },
                        }}
                        onChange={(e) => {
                            const { value } = e.target;
                            setForm((prev) => ({ ...prev, [key]: value }));
                        }}
                    />
                ))}
            </div>
            <div className="nutrition-macros-footer">
                {day.macrosEntered && (
                    <span>{translate("macros_entered_hint")}</span>
                )}
                <Button
                    variant="contained"
                    size="small"
                    disabled={!canSave}
                    onClick={onSave}
                >
                    {translate("save_macros")}
                </Button>
            </div>
        </div>
    );
}
