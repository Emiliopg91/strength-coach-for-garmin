import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { NutritionItem } from "@/utils/backend/models";
import { HealthUtils, Macros, MAX_MACRO } from "@/utils/HealthUtils";
import { Button, TextField } from "@mui/material";
import { useContext, useState } from "react";

const MACROS = ["protein", "carbs", "fat"] as const;

type Props = {
    day: NutritionItem;
    onSaved: () => void;
};

/** The macronutrients eaten on a day, to enter or change them. */
export function MacrosForm({ day, onSaved }: Props) {
    const { translate } = useContext(I18nSettingsContext);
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
                        value={form[key]}
                        slotProps={{
                            htmlInput: {
                                className: "no-spinner",
                                inputMode: "numeric",
                                min: 0,
                                max: MAX_MACRO,
                                step: 1,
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
