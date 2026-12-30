import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { FoodNutrients } from "@/utils/backend/models";
import { MACROS } from "@/utils/FoodUtils";
import { TextField } from "@mui/material";
import { useContext } from "react";

/** What is typed in the fields. The calories are null while they are those of the macronutrients. */
export type NutrientTexts = Record<(typeof MACROS)[number], string> & {
    calories: string | null;
};

type Props = {
    texts: NutrientTexts;
    /** What was typed, or worked out; undefined for each value not valid */
    parsed: Record<keyof FoodNutrients, number | null | undefined>;
    onChange: (texts: NutrientTexts) => void;
};

/** The macronutrients and the calories, worked out from them until typed. */
export function NutrientFields({ texts, parsed, onChange }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const { calories } = texts;
    return (
        <>
            {MACROS.map((key) => (
                <TextField
                    key={key}
                    size="small"
                    label={`${translate(key)} (g)`}
                    value={texts[key]}
                    error={parsed[key] === undefined}
                    slotProps={{ htmlInput: { inputMode: "decimal" } }}
                    onChange={(e) =>
                        onChange({ ...texts, [key]: e.target.value })
                    }
                />
            ))}
            <TextField
                size="small"
                label={`${translate("calories")} (kcal)`}
                value={calories ?? parsed.calories ?? ""}
                error={!!calories && parsed.calories === undefined}
                helperText={translate("quick_add_calories_hint")}
                slotProps={{ htmlInput: { inputMode: "decimal" } }}
                onChange={(e) =>
                    onChange({ ...texts, calories: e.target.value })
                }
                // Left empty, they are worked out again
                onBlur={() =>
                    calories?.trim() === "" &&
                    onChange({ ...texts, calories: null })
                }
            />
        </>
    );
}
