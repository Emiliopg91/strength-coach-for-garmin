import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { FoodServing } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { TextField } from "@mui/material";
import { useContext } from "react";

type Props = {
    serving: FoodServing;
    /** Servings as typed */
    text: string;
    onChange: (text: string) => void;
};

/** How many times a serving was eaten, with the grams or milliliters it is if known: 0.5 × 100 g = 50 g. */
export function QuantityField({ serving, text, onChange }: Props) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const quantity = FoodUtils.parseQuantity(text, serving);
    const measure = FoodUtils.measure(serving);

    return (
        <TextField
            autoFocus
            size="small"
            label={`${translate("food_amount")} (× ${FoodUtils.servingName(serving, formatNumber, translate)})`}
            value={text}
            error={quantity === undefined}
            helperText={
                measure &&
                quantity !== undefined &&
                `= ${formatNumber(measure.amount * quantity, 2, 0)} ${measure.unit}`
            }
            slotProps={{ htmlInput: { inputMode: "decimal" } }}
            onChange={(e) => onChange(e.target.value)}
        />
    );
}
