import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { CustomFood, Food, OtherNutrients } from "@/utils/backend/models";
import { FoodUtils, OTHER_NUTRIENTS } from "@/utils/FoodUtils";
import ExpandMoreIcon from "@mui/icons-material/ExpandMore";
import {
    Accordion,
    AccordionDetails,
    AccordionSummary,
    Button,
    MenuItem,
    TextField,
} from "@mui/material";
import { useContext, useEffect, useEffectEvent, useState } from "react";
import { NutrientFields, NutrientTexts } from "../NutrientFields";

/** Characters allowed in the name and the brand. */
const MAX_NAME = 100;

type Props = {
    /** Undefined for a new one */
    custom?: CustomFood;
    onClose: () => void;
    /** With the food to log, null if Connect doesn't tell it */
    onSaved: (food: Food | null) => void;
};

/** A food the user has created in Connect, to change it, or a new one. */
export function CustomFoodModal({ custom, onClose, onSaved }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const food = custom?.food;
    const serving = food?.servings[0];
    const text = (value: number | null | undefined) =>
        value == null ? "" : String(value);

    const [name, setName] = useState(food?.name ?? "");
    const [brand, setBrand] = useState(food?.brand ?? "");
    const [unit, setUnit] = useState(serving?.unit ?? "");
    const [allowed, setAllowed] = useState<string[]>([]);
    const [unitsText, setUnitsText] = useState(text(serving?.units ?? 100));
    const [texts, setTexts] = useState<NutrientTexts>({
        protein: text(serving?.nutrients.protein),
        carbs: text(serving?.nutrients.carbs),
        fat: text(serving?.nutrients.fat),
        calories: text(serving?.nutrients.calories) || null,
    });
    const [others, setOthers] = useState<
        Partial<Record<keyof OtherNutrients, string>>
    >(() =>
        Object.fromEntries(
            OTHER_NUTRIENTS.map(({ key }) => [key, text(custom?.other[key])]),
        ),
    );

    const loadUnits = useEffectEvent(() => {
        withLoading(BackendClient.getCustomFoodUnits()).then((units) => {
            setAllowed(units);
            setUnit((current) => current || FoodUtils.defaultUnit(units));
        });
    });
    useEffect(() => loadUnits(), []);

    const units = FoodUtils.parseUnits(unitsText);
    const parsed = FoodUtils.parseFoodNutrients({
        ...texts,
        calories: texts.calories ?? "",
    });
    const { calories, protein, carbs, fat } = parsed;
    const other = FoodUtils.parseOtherNutrients(others);
    const values =
        name.trim() === "" ||
        unit === "" ||
        units === undefined ||
        calories == null ||
        protein === undefined ||
        carbs === undefined ||
        fat === undefined ||
        other === undefined
            ? undefined
            : {
                  id: food?.id ?? null,
                  name,
                  brand,
                  unit,
                  units,
                  nutrients: { calories, protein, carbs, fat },
                  other,
              };

    const save = () => {
        if (values) {
            withLoading(BackendClient.saveCustomFood(values)).then((saved) => {
                onClose();
                onSaved(saved);
            });
        }
    };

    return (
        <Modal
            size="sm"
            onClose={onClose}
            header={<span>{food?.name ?? translate("new_custom_food")}</span>}
            body={
                <form
                    className="dialog-fields dialog-fields-labelled"
                    noValidate
                    onSubmit={(e) => {
                        e.preventDefault();
                        save();
                    }}
                >
                    <TextField
                        autoFocus={!food}
                        size="small"
                        label={translate("name")}
                        value={name}
                        slotProps={{ htmlInput: { maxLength: MAX_NAME } }}
                        onChange={(e) => setName(e.target.value)}
                    />
                    <TextField
                        size="small"
                        label={translate("food_brand")}
                        value={brand}
                        slotProps={{ htmlInput: { maxLength: MAX_NAME } }}
                        onChange={(e) => setBrand(e.target.value)}
                    />
                    <div className="custom-food-serving">
                        <TextField
                            size="small"
                            label={translate("food_serving")}
                            value={unitsText}
                            error={units === undefined}
                            slotProps={{ htmlInput: { inputMode: "decimal" } }}
                            onChange={(e) => setUnitsText(e.target.value)}
                        />
                        <TextField
                            select
                            size="small"
                            label={translate("food_unit")}
                            value={unit}
                            onChange={(e) => setUnit(e.target.value)}
                        >
                            {/* The one it has may not be allowed any more */}
                            {[...new Set([unit, ...allowed])]
                                .filter(Boolean)
                                .map((option) => (
                                    <MenuItem key={option} value={option}>
                                        {FoodUtils.unit(
                                            { unit: option },
                                            translate,
                                        )}
                                    </MenuItem>
                                ))}
                        </TextField>
                    </div>
                    <NutrientFields
                        texts={texts}
                        parsed={parsed}
                        onChange={setTexts}
                    />
                    <Accordion disableGutters className="collapsible-panel">
                        <AccordionSummary
                            expandIcon={<ExpandMoreIcon />}
                            className="collapsible-summary"
                        >
                            <b>{translate("other_nutrients")}</b>
                        </AccordionSummary>
                        <AccordionDetails className="other-nutrients">
                            {OTHER_NUTRIENTS.map(({ key, label, unit }) => (
                                <TextField
                                    key={key}
                                    size="small"
                                    label={`${translate(label)} (${unit})`}
                                    value={others[key] ?? ""}
                                    error={
                                        FoodUtils.parseOtherNutrient(
                                            key,
                                            others[key],
                                        ) === undefined
                                    }
                                    slotProps={{
                                        htmlInput: { inputMode: "decimal" },
                                    }}
                                    onChange={(e) => {
                                        const { value } = e.target;
                                        setOthers((current) => ({
                                            ...current,
                                            [key]: value,
                                        }));
                                    }}
                                />
                            ))}
                        </AccordionDetails>
                    </Accordion>
                    <div className="food-actions">
                        <Button onClick={onClose}>{translate("cancel")}</Button>
                        <Button
                            type="submit"
                            variant="contained"
                            disabled={!values}
                        >
                            {translate("save")}
                        </Button>
                    </div>
                </form>
            }
        />
    );
}
