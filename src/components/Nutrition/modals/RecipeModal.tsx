import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { Recipe } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { Button, TextField } from "@mui/material";
import { ReactNode, useContext, useState } from "react";
import { FoodListEditor } from "../FoodListEditor";
import { Nutrients } from "../Nutrients";

const NEW_RECIPE: Recipe = {
    id: null,
    name: "",
    servings: 1,
    notes: null,
    ingredients: [],
};

type Props = {
    /** Undefined for a new one */
    recipe?: Recipe;
    onClose: () => void;
    onSaved: () => void;
};

/** A recipe of Connect, to see it, change it or create it. */
export function RecipeModal({ recipe = NEW_RECIPE, onClose, onSaved }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [name, setName] = useState(recipe.name);
    const [servingsText, setServingsText] = useState(
        FoodUtils.quantityText(recipe.servings),
    );
    const [notes, setNotes] = useState(recipe.notes ?? "");
    const [ingredients, setIngredients] = useState(recipe.ingredients);
    const [picking, setPicking] = useState(false);
    const servings = FoodUtils.parsePositive(servingsText);

    const save = () => {
        if (servings !== undefined) {
            withLoading(
                BackendClient.saveRecipe({
                    id: recipe.id,
                    name,
                    servings,
                    notes,
                    ingredients,
                }),
            ).then(() => {
                onSaved();
                onClose();
            });
        }
    };

    const form = (list: ReactNode) => (
        <div className="dialog-fields dialog-fields-labelled">
            <TextField
                autoFocus={recipe.id == null}
                size="small"
                label={translate("name")}
                value={name}
                slotProps={{ htmlInput: { maxLength: 100 } }}
                onChange={(e) => setName(e.target.value)}
            />
            <TextField
                size="small"
                label={translate("recipe_servings")}
                value={servingsText}
                error={servings === undefined}
                slotProps={{ htmlInput: { inputMode: "decimal" } }}
                onChange={(e) => setServingsText(e.target.value)}
            />
            {list}
            {ingredients.length > 0 && servings !== undefined && (
                <section className="recipe-serving">
                    <strong>{translate("recipe_per_serving")}</strong>
                    <Nutrients
                        nutrients={FoodUtils.recipeNutrients(
                            ingredients,
                            servings,
                        )}
                    />
                </section>
            )}
            <TextField
                multiline
                size="small"
                label={translate("notes")}
                value={notes}
                slotProps={{ htmlInput: { maxLength: 2000 } }}
                onChange={(e) => setNotes(e.target.value)}
            />
            <div className="food-actions">
                <Button onClick={onClose}>{translate("cancel")}</Button>
                <Button
                    variant="contained"
                    disabled={
                        name.trim() === "" ||
                        servings === undefined ||
                        ingredients.length === 0
                    }
                    onClick={save}
                >
                    {translate("save")}
                </Button>
            </div>
        </div>
    );

    return (
        <Modal
            size="sm"
            onClose={onClose}
            header={
                <span>
                    {picking
                        ? translate("add_ingredient")
                        : recipe.name || translate("new_recipe")}
                </span>
            }
            body={
                <FoodListEditor
                    foods={ingredients}
                    onChange={setIngredients}
                    picking={picking}
                    onPicking={setPicking}
                    labels={{
                        title: "ingredients",
                        add: "add_ingredient",
                        remove: "remove_ingredient",
                    }}
                >
                    {form}
                </FoodListEditor>
            }
        />
    );
}
