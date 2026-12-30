import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { CustomMeal } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { Button, TextField } from "@mui/material";
import { useContext, useState } from "react";
import { FoodListEditor } from "../FoodListEditor";
import { Nutrients } from "../Nutrients";

const NEW_MEAL: CustomMeal = { id: null, name: "", foods: [] };

type Props = {
    /** Without an id for a new one, which may have foods already */
    meal?: CustomMeal;
    /** Something to tell about its foods */
    hint?: string;
    onClose: () => void;
    onSaved?: () => void;
};

/** A meal of the user in Connect, some foods to log at once, to see it, change it or create it. */
export function CustomMealModal({
    meal = NEW_MEAL,
    hint,
    onClose,
    onSaved,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [name, setName] = useState(meal.name);
    const [foods, setFoods] = useState(meal.foods);
    const [picking, setPicking] = useState(false);

    const save = () => {
        withLoading(
            BackendClient.saveCustomMeal({ id: meal.id, name, foods }),
        ).then(() => {
            onSaved?.();
            onClose();
        });
    };

    return (
        <Modal
            size="sm"
            onClose={onClose}
            header={
                <span>
                    {picking
                        ? translate("add_food")
                        : meal.name || translate("new_custom_meal")}
                </span>
            }
            body={
                <FoodListEditor
                    foods={foods}
                    onChange={setFoods}
                    picking={picking}
                    onPicking={setPicking}
                    recipes
                    labels={{
                        title: "custom_meal_foods",
                        add: "add_food",
                        remove: "remove_food",
                    }}
                >
                    {(list) => (
                        <div className="dialog-fields dialog-fields-labelled">
                            <TextField
                                autoFocus={meal.id == null}
                                size="small"
                                label={translate("name")}
                                value={name}
                                slotProps={{ htmlInput: { maxLength: 100 } }}
                                onChange={(e) => setName(e.target.value)}
                            />
                            {list}
                            {hint && <p className="food-meals-hint">{hint}</p>}
                            {foods.length > 0 && (
                                <section className="recipe-serving">
                                    <strong>{translate("total")}</strong>
                                    <Nutrients
                                        nutrients={FoodUtils.mealNutrients(
                                            foods,
                                        )}
                                    />
                                </section>
                            )}
                            <div className="food-actions">
                                <Button onClick={onClose}>
                                    {translate("cancel")}
                                </Button>
                                <Button
                                    variant="contained"
                                    disabled={
                                        name.trim() === "" || foods.length === 0
                                    }
                                    onClick={save}
                                >
                                    {translate("save")}
                                </Button>
                            </div>
                        </div>
                    )}
                </FoodListEditor>
            }
        />
    );
}
