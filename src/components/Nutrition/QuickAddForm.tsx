import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { FoodNutrients } from "@/utils/backend/models";
import { FoodUtils, MACROS } from "@/utils/FoodUtils";
import { Button, TextField } from "@mui/material";
import { useContext, useState } from "react";

/** Characters Connect allows in the name. */
const MAX_NAME = 100;

type Props = {
    onBack: () => void;
    onAdd: (name: string | null, nutrients: FoodNutrients) => void;
};

/** Macronutrients or calories to log without choosing a food, with a name if wanted. */
export function QuickAddForm({ onBack, onAdd }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const [name, setName] = useState("");
    const [macros, setMacros] = useState({ protein: "", carbs: "", fat: "" });
    // Those of the macronutrients until typed: null, and not empty, so the field can be cleared to type
    const [typed, setTyped] = useState<string | null>(null);
    const parsed = FoodUtils.parseQuickAdd({
        ...macros,
        calories: typed ?? "",
    });
    const { calories, protein, carbs, fat } = parsed;
    const nutrients: FoodNutrients | undefined =
        calories === undefined ||
        protein === undefined ||
        carbs === undefined ||
        fat === undefined
            ? undefined
            : { calories, protein, carbs, fat };

    return (
        <form
            className="dialog-fields dialog-fields-labelled"
            noValidate
            onSubmit={(e) => {
                e.preventDefault();
                if (nutrients) {
                    onAdd(name.trim() || null, nutrients);
                }
            }}
        >
            <TextField
                autoFocus
                size="small"
                label={translate("name")}
                value={name}
                slotProps={{ htmlInput: { maxLength: MAX_NAME } }}
                onChange={(e) => setName(e.target.value)}
            />
            {MACROS.map((key) => (
                <TextField
                    key={key}
                    size="small"
                    label={`${translate(key)} (g)`}
                    value={macros[key]}
                    error={parsed[key] === undefined}
                    slotProps={{ htmlInput: { inputMode: "decimal" } }}
                    onChange={(e) => {
                        const { value } = e.target;
                        setMacros((prev) => ({ ...prev, [key]: value }));
                    }}
                />
            ))}
            <TextField
                size="small"
                label={`${translate("calories")} (kcal)`}
                value={typed ?? calories ?? ""}
                error={!!typed && calories === undefined}
                helperText={translate("quick_add_calories_hint")}
                slotProps={{ htmlInput: { inputMode: "numeric" } }}
                onChange={(e) => setTyped(e.target.value)}
                // Left empty, they are worked out again
                onBlur={() => !typed?.trim() && setTyped(null)}
            />
            <div className="food-actions">
                <Button onClick={onBack}>{translate("cancel")}</Button>
                <Button type="submit" variant="contained" disabled={!nutrients}>
                    {translate("add")}
                </Button>
            </div>
        </form>
    );
}
