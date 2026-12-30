import { ConfirmDialog } from "@/components/Dialogs/ConfirmDialog";
import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { BackendListener } from "@/utils/backend/listener";
import {
    CustomFood,
    CustomMeal,
    CustomMealSummary,
    Recipe,
    RecipeSummary,
} from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { openableRow } from "@/utils/RowUtils";
import AddIcon from "@mui/icons-material/Add";
import DeleteIcon from "@mui/icons-material/Delete";
import { Button, IconButton, Tab, Tabs } from "@mui/material";
import { useContext, useEffect, useEffectEvent, useState } from "react";
import { CustomMealRows } from "../CustomMealRows";
import { FavoriteButton } from "../FavoriteButton";
import { FoodPicker } from "../FoodPicker";
import { Nutrients } from "../Nutrients";
import { CustomFoodModal } from "./CustomFoodModal";
import { CustomMealModal } from "./CustomMealModal";
import { RecipeModal } from "./RecipeModal";

/** The recipes of the user, to open them, create them or delete them. */
function Recipes() {
    const { translate } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [recipes, setRecipes] = useState<RecipeSummary[]>();
    const [editing, setEditing] = useState<{ recipe?: Recipe }>();
    const [deleting, setDeleting] = useState<RecipeSummary>();

    const load = () => {
        withLoading(BackendClient.getRecipes()).then(setRecipes);
    };
    const loadFirst = useEffectEvent(load);
    useEffect(() => loadFirst(), []);

    const open = (id: string) => {
        withLoading(BackendClient.getRecipe(id)).then((recipe) =>
            setEditing({ recipe }),
        );
    };

    const remove = (id: string) => {
        setDeleting(undefined);
        withLoading(BackendClient.deleteRecipe(id)).then(() =>
            setRecipes((current) => current?.filter((r) => r.id !== id)),
        );
    };

    return (
        <div className="dialog-fields">
            {recipes?.length === 0 && <span>{translate("no_recipes")}</span>}
            <section>
                {FoodUtils.byName(recipes ?? []).map((recipe) => (
                    <div
                        key={recipe.id}
                        role="button"
                        className="food-row"
                        {...openableRow(() => open(recipe.id))}
                    >
                        <span className="food-name">{recipe.name}</span>
                        {recipe.food && (
                            <Nutrients
                                nutrients={recipe.food.servings[0].nutrients}
                            />
                        )}
                        <IconButton
                            size="small"
                            title={translate("delete_recipe")}
                            aria-label={translate("delete_recipe")}
                            onClick={(e) => {
                                // Not to open it too
                                e.stopPropagation();
                                setDeleting(recipe);
                            }}
                        >
                            <DeleteIcon fontSize="small" />
                        </IconButton>
                    </div>
                ))}
            </section>
            <div className="food-actions">
                <Button startIcon={<AddIcon />} onClick={() => setEditing({})}>
                    {translate("new_recipe")}
                </Button>
            </div>
            {editing && (
                <RecipeModal
                    recipe={editing.recipe}
                    onClose={() => setEditing(undefined)}
                    onSaved={load}
                />
            )}
            {deleting && (
                <ConfirmDialog
                    title="delete_recipe"
                    message="confirm_delete_from_connect"
                    messageValues={[deleting.name]}
                    confirmLabel="delete"
                    onConfirm={() => remove(deleting.id)}
                    onCancel={() => setDeleting(undefined)}
                />
            )}
        </div>
    );
}

/** The foods the user has created, to open them, create them or delete them. */
function CustomFoods() {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [foods, setFoods] = useState<CustomFood[]>();
    const [editing, setEditing] = useState<{ custom?: CustomFood }>();
    const [deleting, setDeleting] = useState<CustomFood>();

    const load = () => {
        withLoading(BackendClient.getCustomFoods()).then(setFoods);
    };
    const loadFirst = useEffectEvent(load);
    useEffect(() => loadFirst(), []);
    // The coach may create one
    useBackendEvent<void>(BackendListener.onDataChanged, load);

    const remove = (id: string) => {
        setDeleting(undefined);
        withLoading(BackendClient.deleteCustomFood(id)).then(() =>
            setFoods((current) => current?.filter((f) => f.food.id !== id)),
        );
    };

    return (
        <div className="dialog-fields">
            {foods?.length === 0 && <span>{translate("no_custom_foods")}</span>}
            <section>
                {foods
                    ?.toSorted((a, b) => a.food.name.localeCompare(b.food.name))
                    .map((custom) => {
                        const { food } = custom;
                        const serving = food.servings[0];
                        return (
                            <div
                                key={food.id}
                                role="button"
                                className="food-row"
                                {...openableRow(() => setEditing({ custom }))}
                            >
                                <span className="food-name">
                                    {food.name}
                                    <small>
                                        {[
                                            food.brand,
                                            FoodUtils.servingName(
                                                serving,
                                                formatNumber,
                                                translate,
                                            ),
                                        ]
                                            .filter(Boolean)
                                            .join(" · ")}
                                    </small>
                                </span>
                                <Nutrients nutrients={serving.nutrients} />
                                <IconButton
                                    size="small"
                                    title={translate("delete_custom_food")}
                                    aria-label={translate("delete_custom_food")}
                                    onClick={(e) => {
                                        // Not to open it too
                                        e.stopPropagation();
                                        setDeleting(custom);
                                    }}
                                >
                                    <DeleteIcon fontSize="small" />
                                </IconButton>
                            </div>
                        );
                    })}
            </section>
            <div className="food-actions">
                <Button startIcon={<AddIcon />} onClick={() => setEditing({})}>
                    {translate("new_custom_food")}
                </Button>
            </div>
            {editing && (
                <CustomFoodModal
                    custom={editing.custom}
                    onClose={() => setEditing(undefined)}
                    onSaved={load}
                />
            )}
            {deleting && (
                <ConfirmDialog
                    title="delete_custom_food"
                    message="confirm_delete_from_connect"
                    messageValues={[deleting.food.name]}
                    confirmLabel="delete"
                    onConfirm={() => remove(deleting.food.id)}
                    onCancel={() => setDeleting(undefined)}
                />
            )}
        </div>
    );
}

/** The meals of the user, some foods to log at once, to open them, create them or delete them. */
function CustomMeals() {
    const { translate } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [meals, setMeals] = useState<CustomMealSummary[]>();
    // Undefined until they are known
    const [favorites, setFavorites] = useState<CustomMealSummary[]>();
    const [editing, setEditing] = useState<{ meal?: CustomMeal }>();
    const [deleting, setDeleting] = useState<CustomMealSummary>();

    const load = () => {
        withLoading(BackendClient.getCustomMeals()).then(setMeals);
        BackendClient.getFavorites()
            .then(({ meals }) => setFavorites(meals))
            .catch(() => console.warn("Could not get the favorite meals"));
    };
    const loadFirst = useEffectEvent(load);
    useEffect(() => loadFirst(), []);
    // The coach may create one
    useBackendEvent<void>(BackendListener.onDataChanged, load);

    const open = (id: number) => {
        withLoading(BackendClient.getCustomMeal(id)).then((meal) =>
            setEditing({ meal }),
        );
    };

    const setFavorite = (meal: CustomMealSummary, favorite: boolean) => {
        withLoading(BackendClient.setFavoriteMeal(meal.id, favorite)).then(() =>
            setFavorites((known) =>
                FoodUtils.withFavoriteMeal(known, meal, favorite),
            ),
        );
    };

    const remove = (id: number) => {
        setDeleting(undefined);
        withLoading(BackendClient.deleteCustomMeal(id)).then(() =>
            setMeals((current) => current?.filter((m) => m.id !== id)),
        );
    };

    return (
        <div className="dialog-fields">
            {meals?.length === 0 && <span>{translate("no_custom_meals")}</span>}
            {meals && (
                <CustomMealRows
                    meals={meals}
                    onSelect={(meal) => open(meal.id)}
                    action={(meal) => (
                        <>
                            {favorites && (
                                <FavoriteButton
                                    favorite={favorites.some(
                                        (m) => m.id === meal.id,
                                    )}
                                    onChange={(favorite) =>
                                        setFavorite(meal, favorite)
                                    }
                                />
                            )}
                            <IconButton
                                size="small"
                                title={translate("delete_custom_meal")}
                                aria-label={translate("delete_custom_meal")}
                                onClick={(e) => {
                                    // Not to open it too
                                    e.stopPropagation();
                                    setDeleting(meal);
                                }}
                            >
                                <DeleteIcon fontSize="small" />
                            </IconButton>
                        </>
                    )}
                />
            )}
            <div className="food-actions">
                <Button startIcon={<AddIcon />} onClick={() => setEditing({})}>
                    {translate("new_custom_meal")}
                </Button>
            </div>
            {editing && (
                <CustomMealModal
                    meal={editing.meal}
                    onClose={() => setEditing(undefined)}
                    onSaved={load}
                />
            )}
            {deleting && (
                <ConfirmDialog
                    title="delete_custom_meal"
                    message="confirm_delete_from_connect"
                    messageValues={[deleting.name]}
                    confirmLabel="delete"
                    onConfirm={() => remove(deleting.id)}
                    onCancel={() => setDeleting(undefined)}
                />
            )}
        </div>
    );
}

/** The favorite foods, the foods and meals created and the recipes the user has in Connect, to manage them. */
export function FoodLibraryModal({ onClose }: { onClose: () => void }) {
    const { translate } = useContext(I18nSettingsContext);
    const [tab, setTab] = useState<
        "favorites" | "custom" | "meals" | "recipes"
    >("favorites");

    return (
        <Modal
            size="sm"
            onClose={onClose}
            header={<span>{translate("my_foods")}</span>}
            body={
                <div className="dialog-fields">
                    <Tabs
                        variant="fullWidth"
                        value={tab}
                        onChange={(_, value) => setTab(value)}
                    >
                        <Tab
                            value="favorites"
                            label={translate("favorite_foods")}
                        />
                        <Tab value="custom" label={translate("custom_foods")} />
                        <Tab value="meals" label={translate("custom_meals")} />
                        <Tab value="recipes" label={translate("recipes")} />
                    </Tabs>
                    {tab === "favorites" && <FoodPicker />}
                    {tab === "custom" && <CustomFoods />}
                    {tab === "meals" && <CustomMeals />}
                    {tab === "recipes" && <Recipes />}
                </div>
            }
        />
    );
}
