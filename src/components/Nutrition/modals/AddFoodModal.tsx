import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import {
    Food,
    FoodDay,
    FoodMeal,
    FoodPage,
    UsualFoods,
} from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { openableRow } from "@/utils/RowUtils";
import StarIcon from "@mui/icons-material/Star";
import StarBorderIcon from "@mui/icons-material/StarBorder";
import {
    Autocomplete,
    Button,
    IconButton,
    MenuItem,
    Tab,
    Tabs,
    TextField,
} from "@mui/material";
import { useContext, useEffect, useState } from "react";
import { Nutrients } from "../Nutrients";
import { QuantityField } from "../QuantityField";

/** Letters typed from which searches are suggested. */
const MIN_QUERY = 2;

/** The lists to choose from without searching: their title and what to say without foods. */
const USUAL_LISTS = {
    recent: ["recent_foods", "no_recent_foods"],
    favorites: ["favorite_foods", "no_favorite_foods"],
} as const satisfies Record<keyof UsualFoods, readonly [string, string]>;

/** The amount of the food chosen, with what it has. */
function FoodAmount({
    food,
    onBack,
    onAdd,
}: {
    food: Food;
    onBack: () => void;
    /** With the servings eaten */
    onAdd: (serving: string, quantity: number) => void;
}) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const [serving, setServing] = useState(() =>
        FoodUtils.defaultServing(food.servings),
    );
    const [text, setText] = useState("1");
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
                        {FoodUtils.servingName(s, formatNumber)}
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
                    {translate("add")}
                </Button>
            </div>
        </div>
    );
}

/** Some foods to choose from, with a star to mark the favorites. */
function FoodOptions({
    foods,
    favorites,
    onSelect,
    onFavorite,
}: {
    foods: Food[];
    /** Undefined until they are known */
    favorites: Food[] | undefined;
    onSelect: (food: Food) => void;
    onFavorite: (food: Food, favorite: boolean) => void;
}) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    return (
        <section>
            {foods.map((food) => {
                const serving = FoodUtils.defaultServing(food.servings);
                const favorite = favorites?.some((f) => f.id === food.id);
                const favoriteLabel = translate(
                    favorite ? "remove_favorite" : "add_favorite",
                );
                return (
                    <div
                        key={food.id}
                        role="button"
                        className="food-row"
                        {...openableRow(() => onSelect(food))}
                    >
                        <span className="food-name">
                            {food.name}
                            <small>
                                {[
                                    food.brand,
                                    FoodUtils.servingName(
                                        serving,
                                        formatNumber,
                                    ),
                                ]
                                    .filter(Boolean)
                                    .join(" · ")}
                            </small>
                        </span>
                        <Nutrients nutrients={serving.nutrients} />
                        {favorite !== undefined && (
                            <IconButton
                                size="small"
                                className={favorite ? "food-favorite" : ""}
                                title={favoriteLabel}
                                aria-label={favoriteLabel}
                                onClick={(e) => {
                                    // Not to choose the food too
                                    e.stopPropagation();
                                    onFavorite(food, !favorite);
                                }}
                            >
                                {favorite ? (
                                    <StarIcon fontSize="small" />
                                ) : (
                                    <StarBorderIcon fontSize="small" />
                                )}
                            </IconButton>
                        )}
                    </div>
                );
            })}
        </section>
    );
}

type Props = {
    /** Local midnight of the day, Unix seconds */
    date: number;
    meal: FoodMeal;
    onClose: () => void;
    /** With the day as it is left, if known */
    onAdded: (day: FoodDay | null) => void;
};

/** Searches the food database of Connect, or picks a usual food, to log it in a meal. */
export function AddFoodModal({ date, meal, onClose, onAdded }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [query, setQuery] = useState("");
    // The suggestions with what was typed to get them, so the old ones aren't shown for another text
    const [suggestions, setSuggestions] = useState<{
        query: string;
        options: string[];
    }>();
    const [usual, setUsual] = useState<UsualFoods>();
    const [list, setList] = useState<keyof UsualFoods>("recent");
    const [results, setResults] = useState<FoodPage & { query: string }>();
    const [food, setFood] = useState<Food>();
    const typed = query.trim();

    useEffect(() => {
        let current = true;
        BackendClient.getUsualFoods(date, meal.id)
            .then((foods) => {
                if (current) {
                    setUsual(foods);
                }
            })
            .catch(() => console.warn("Could not get the usual foods"));
        return () => {
            current = false;
        };
    }, [date, meal.id]);

    // Debounced, and only the answer to the latest text counts
    useEffect(() => {
        if (typed.length < MIN_QUERY) {
            return;
        }
        let current = true;
        const timer = setTimeout(() => {
            BackendClient.suggestFoods(typed)
                .then((options) => {
                    if (current) {
                        setSuggestions({ query: typed, options });
                    }
                })
                .catch(() => console.warn("Could not get the suggestions"));
        }, 300);
        return () => {
            current = false;
            clearTimeout(timer);
        };
    }, [typed]);

    /** Looks for `text`, or for more foods of the same search after those of `previous`. */
    const search = (text: string, previous?: FoodPage) => {
        if (text === "") {
            setResults(undefined);
            return;
        }
        const start = previous?.count ?? 0;
        withLoading(BackendClient.searchFoods(text, start)).then((page) => {
            const known = previous?.foods ?? [];
            const ids = new Set(known.map((f) => f.id));
            setResults({
                query: text,
                foods: [...known, ...page.foods.filter((f) => !ids.has(f.id))],
                count: start + page.count,
                more: page.more && page.count > 0,
            });
        });
    };

    const setFavorite = (chosen: Food, favorite: boolean) => {
        const serving = FoodUtils.defaultServing(chosen.servings).id;
        withLoading(
            BackendClient.setFavoriteFood(chosen, serving, favorite),
        ).then(() =>
            setUsual((foods) => {
                const others = foods?.favorites.filter(
                    (f) => f.id !== chosen.id,
                );
                return (
                    foods &&
                    others && {
                        ...foods,
                        favorites: favorite ? [chosen, ...others] : others,
                    }
                );
            }),
        );
    };

    const add = (chosen: Food, serving: string, quantity: number) => {
        withLoading(
            BackendClient.logFood(date, meal.id, chosen, serving, quantity),
        ).then((day) => {
            onAdded(day);
            onClose();
        });
    };

    return (
        <Modal
            size="sm"
            onClose={onClose}
            header={
                <span>
                    {translate("add_food")} ·{" "}
                    {FoodUtils.mealName(meal, translate)}
                </span>
            }
            body={
                food ? (
                    <FoodAmount
                        food={food}
                        onBack={() => setFood(undefined)}
                        onAdd={(serving, quantity) =>
                            add(food, serving, quantity)
                        }
                    />
                ) : (
                    <div className="dialog-fields dialog-fields-labelled">
                        <Autocomplete
                            freeSolo
                            size="small"
                            options={
                                typed.length >= MIN_QUERY &&
                                suggestions?.query === typed
                                    ? suggestions.options
                                    : []
                            }
                            // Connect already matched them
                            filterOptions={(options) => options}
                            inputValue={query}
                            onInputChange={(_, text) => setQuery(text)}
                            // A suggestion chosen, Enter or the field cleared
                            onChange={(_, text) => search(text?.trim() ?? "")}
                            renderInput={(params) => (
                                <TextField
                                    {...params}
                                    autoFocus
                                    label={translate("search_food")}
                                />
                            )}
                        />
                        {results ? (
                            <>
                                {results.foods.length == 0 && (
                                    <span>{translate("no_foods_found")}</span>
                                )}
                                <FoodOptions
                                    foods={results.foods}
                                    favorites={usual?.favorites}
                                    onSelect={setFood}
                                    onFavorite={setFavorite}
                                />
                                {results.more && (
                                    <Button
                                        onClick={() =>
                                            search(results.query, results)
                                        }
                                    >
                                        {translate("more_foods")}
                                    </Button>
                                )}
                            </>
                        ) : (
                            usual && (
                                <>
                                    <Tabs
                                        variant="fullWidth"
                                        value={list}
                                        onChange={(_, value) => setList(value)}
                                    >
                                        {Object.entries(USUAL_LISTS).map(
                                            ([key, [title]]) => (
                                                <Tab
                                                    key={key}
                                                    value={key}
                                                    label={translate(title)}
                                                />
                                            ),
                                        )}
                                    </Tabs>
                                    {usual[list].length === 0 && (
                                        <span>
                                            {translate(USUAL_LISTS[list][1])}
                                        </span>
                                    )}
                                    <FoodOptions
                                        foods={usual[list]}
                                        favorites={usual.favorites}
                                        onSelect={setFood}
                                        onFavorite={setFavorite}
                                    />
                                </>
                            )
                        )}
                    </div>
                )
            }
        />
    );
}
