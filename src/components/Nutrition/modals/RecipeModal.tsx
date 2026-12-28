import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { Food, Recipe, RecipeIngredient } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { openableRow } from "@/utils/RowUtils";
import AddIcon from "@mui/icons-material/Add";
import CloseIcon from "@mui/icons-material/Close";
import { Button, IconButton, TextField } from "@mui/material";
import { useContext, useState } from "react";
import { FoodAmount } from "../FoodAmount";
import { FoodPicker } from "../FoodPicker";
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
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [name, setName] = useState(recipe.name);
    const [servingsText, setServingsText] = useState(String(recipe.servings));
    const [notes, setNotes] = useState(recipe.notes ?? "");
    const [ingredients, setIngredients] = useState(recipe.ingredients);
    const [picking, setPicking] = useState(false);
    // The food whose amount is being entered, with its position if it is an ingredient already
    const [chosen, setChosen] = useState<{ food: Food; index?: number }>();
    const servings = FoodUtils.parsePositive(servingsText);
    const editing = chosen?.index !== undefined && ingredients[chosen.index];

    const setIngredient = (ingredient: RecipeIngredient, index?: number) => {
        setIngredients((current) =>
            index === undefined
                ? [...current, ingredient]
                : current.map((old, i) => (i === index ? ingredient : old)),
        );
        setChosen(undefined);
        setPicking(false);
    };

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

    const form = (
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
            <section>
                <strong>{translate("ingredients")}</strong>
                {ingredients.map((ingredient, index) => {
                    const { food, quantity } = ingredient;
                    const serving = FoodUtils.ingredientServing(ingredient);
                    return (
                        <div
                            // The same food may be twice
                            key={index}
                            role="button"
                            className="food-row"
                            {...openableRow(() => setChosen({ food, index }))}
                        >
                            <span className="food-name">
                                {food.name}
                                <small>
                                    {[
                                        food.brand,
                                        FoodUtils.amountText(
                                            serving,
                                            quantity,
                                            formatNumber,
                                            translate,
                                        ),
                                    ]
                                        .filter(Boolean)
                                        .join(" · ")}
                                </small>
                            </span>
                            <Nutrients
                                nutrients={FoodUtils.nutrients(
                                    serving,
                                    quantity,
                                )}
                            />
                            <IconButton
                                size="small"
                                title={translate("remove_ingredient")}
                                aria-label={translate("remove_ingredient")}
                                onClick={(e) => {
                                    // Not to change its amount too
                                    e.stopPropagation();
                                    setIngredients((current) =>
                                        current.filter((_, i) => i !== index),
                                    );
                                }}
                            >
                                <CloseIcon fontSize="small" />
                            </IconButton>
                        </div>
                    );
                })}
                <Button
                    startIcon={<AddIcon />}
                    onClick={() => setPicking(true)}
                >
                    {translate("add_ingredient")}
                </Button>
            </section>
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
                <>
                    {chosen && (
                        <FoodAmount
                            food={chosen.food}
                            initial={editing || undefined}
                            onBack={() => setChosen(undefined)}
                            onAdd={(serving, quantity) =>
                                setIngredient(
                                    { food: chosen.food, serving, quantity },
                                    chosen.index,
                                )
                            }
                        />
                    )}
                    {picking && (
                        <div hidden={chosen !== undefined}>
                            <FoodPicker
                                onSelect={(food) => setChosen({ food })}
                            />
                            <div className="food-actions">
                                <Button onClick={() => setPicking(false)}>
                                    {translate("cancel")}
                                </Button>
                            </div>
                        </div>
                    )}
                    {!chosen && !picking && form}
                </>
            }
        />
    );
}
