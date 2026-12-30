import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { FoodNutrients } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { Button, TextField } from "@mui/material";
import { useContext, useState } from "react";
import { NutrientFields, NutrientTexts } from "./NutrientFields";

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
    const [texts, setTexts] = useState<NutrientTexts>({
        protein: "",
        carbs: "",
        fat: "",
        calories: null,
    });
    const parsed = FoodUtils.parseQuickAdd({
        ...texts,
        calories: texts.calories ?? "",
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
            <NutrientFields texts={texts} parsed={parsed} onChange={setTexts} />
            <div className="food-actions">
                <Button onClick={onBack}>{translate("cancel")}</Button>
                <Button type="submit" variant="contained" disabled={!nutrients}>
                    {translate("add")}
                </Button>
            </div>
        </form>
    );
}
