import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { Food } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { Button, MenuItem, TextField } from "@mui/material";
import { useContext, useState } from "react";
import { Nutrients } from "./Nutrients";
import { QuantityField } from "./QuantityField";

/** The amount of the food chosen, with what it has. */
export function FoodAmount({
    food,
    initial,
    onBack,
    onAdd,
}: {
    food: Food;
    /** The serving and how many of them, to change them; without it, one of the one suggested */
    initial?: { serving: string; quantity: number };
    onBack: () => void;
    /** With how many servings */
    onAdd: (serving: string, quantity: number) => void;
}) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const [serving, setServing] = useState(
        () =>
            food.servings.find((s) => s.id === initial?.serving) ??
            FoodUtils.defaultServing(food.servings),
    );
    const [text, setText] = useState(
        FoodUtils.quantityText(initial?.quantity ?? 1),
    );
    const quantity = FoodUtils.parseQuantity(text, serving);

    return (
        <div className="dialog-fields">
            <span className="food-name">
                {food.name}
                <small>{food.brand}</small>
            </span>
            <TextField
                select
                size="small"
                label={translate("food_serving")}
                value={serving.id}
                onChange={(e) => {
                    const chosen = food.servings.find(
                        (s) => s.id === e.target.value,
                    );
                    if (chosen) {
                        setServing(chosen);
                    }
                }}
            >
                {food.servings.map((s) => (
                    <MenuItem key={s.id} value={s.id}>
                        {FoodUtils.servingName(s, formatNumber, translate)}
                    </MenuItem>
                ))}
            </TextField>
            <QuantityField serving={serving} text={text} onChange={setText} />
            <Nutrients
                nutrients={FoodUtils.nutrients(serving, quantity ?? 0)}
            />
            <div className="food-actions">
                <Button onClick={onBack}>{translate("cancel")}</Button>
                <Button
                    variant="contained"
                    disabled={quantity === undefined}
                    onClick={() =>
                        quantity !== undefined && onAdd(serving.id, quantity)
                    }
                >
                    {translate(initial ? "save" : "add")}
                </Button>
            </div>
        </div>
    );
}
