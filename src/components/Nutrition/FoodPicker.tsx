import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import {
    CustomMeal,
    CustomMealSummary,
    Food,
    FoodPage,
    FoodPortion,
    UsualFoods,
} from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { openableRow } from "@/utils/RowUtils";
import AddIcon from "@mui/icons-material/Add";
import { Autocomplete, Button, Tab, Tabs, TextField } from "@mui/material";
import { useContext, useEffect, useState } from "react";
import { CustomMealRows } from "./CustomMealRows";
import { FavoriteButton } from "./FavoriteButton";
import { CustomFoodModal } from "./modals/CustomFoodModal";
import { Nutrients } from "./Nutrients";

/** Letters typed from which searches are suggested. */
const MIN_QUERY = 2;

/** The lists to choose from without searching: their title and what to say without foods. */
const LISTS = {
    recent: ["recent_foods", "no_recent_foods"],
    favorites: ["favorite_foods", "no_favorite_foods"],
    custom: ["custom_foods", "no_custom_foods"],
    meals: ["custom_meals", "no_custom_meals"],
    recipes: ["recipes", "no_recipes"],
} as const;

type List = keyof typeof LISTS;

/** The lists of foods, as the meals of the user aren't one. */
type FoodList = Exclude<List, "meals">;

/** Some foods to choose from, with a star to mark the favorites. */
function FoodOptions({
    foods,
    favorites,
    onSelect,
    onFavorite,
}: {
    foods: Food[];
    /** Undefined until they are known */
    favorites?: Food[];
    /** Without it, the foods are only shown */
    onSelect?: (food: Food) => void;
    /** Without it, they have no star */
    onFavorite?: (food: Food, favorite: boolean) => void;
}) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    return (
        <section>
            {foods.map((food) => {
                const serving = FoodUtils.defaultServing(food.servings);
                const favorite = favorites?.some((f) => f.id === food.id);
                return (
                    <div
                        key={food.id}
                        className="food-row"
                        {...(onSelect && {
                            role: "button",
                            ...openableRow(() => onSelect(food)),
                        })}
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
                        {onFavorite && favorite !== undefined && (
                            <FavoriteButton
                                favorite={favorite}
                                onChange={(marked) => onFavorite(food, marked)}
                            />
                        )}
                    </div>
                );
            })}
        </section>
    );
}

type Props = {
    /**
     * Where the food is going to be logged, with the local midnight of the day in Unix seconds: the recent foods of
     * the meal and the recipes can be chosen too, and not only the favorites and the foods of the user.
     */
    log?: { date: number; meal: number };
    /** With the portion last logged of a favorite. Without it, the foods are only shown, to mark the favorites */
    onSelect?: (food: Food, last?: FoodPortion) => void;
    /** A meal of the user was chosen, only with `log` */
    onSelectMeal?: (meal: CustomMeal) => void;
    /** Whether the recipes can be chosen even without `log` */
    recipes?: boolean;
};

/** Searches the food database of Connect, or shows the foods the user usually takes. */
export function FoodPicker({ log, onSelect, onSelectMeal, recipes }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [query, setQuery] = useState("");
    // The suggestions with what was typed to get them, so the old ones aren't shown for another text
    const [suggestions, setSuggestions] = useState<{
        query: string;
        options: string[];
    }>();
    const lists: List[] = log
        ? ["recent", "favorites", "custom", "meals", "recipes"]
        : onSelect
          ? ["favorites", "custom", ...(recipes ? ["recipes" as const] : [])]
          : ["favorites"];
    const [list, setList] = useState(lists[0]);
    // Each one missing until it's known
    const [foods, setFoods] = useState<Partial<Record<FoodList, Food[]>>>({});
    const [meals, setMeals] = useState<CustomMealSummary[]>();
    // Undefined until they are known, or where a meal can't be chosen
    const [favoriteMeals, setFavoriteMeals] = useState<CustomMealSummary[]>();
    const showsMeals = log !== undefined || onSelect === undefined;
    const shownMeals =
        list === "meals"
            ? meals
            : list === "favorites" && showsMeals
              ? favoriteMeals
              : undefined;
    const shown = list === "meals" ? undefined : foods[list];
    const [creating, setCreating] = useState(false);
    const [results, setResults] = useState<FoodPage & { query: string }>();
    const typed = query.trim();

    const date = log?.date;
    const meal = log?.meal;
    useEffect(() => {
        let current = true;
        const usual: Promise<Partial<UsualFoods>> =
            date !== undefined && meal !== undefined
                ? BackendClient.getUsualFoods(date, meal)
                : BackendClient.getFavorites().then((favorites) => ({
                      favorites,
                  }));
        usual
            .then(({ recent, favorites }) => {
                if (current) {
                    setFoods((known) => ({
                        ...known,
                        recent,
                        favorites: favorites?.foods,
                    }));
                    setFavoriteMeals(favorites?.meals);
                }
            })
            .catch(() => console.warn("Could not get the usual foods"));
        return () => {
            current = false;
        };
    }, [date, meal]);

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
            setFoods((known) => {
                const others = (known.favorites ?? []).filter(
                    (f) => f.id !== chosen.id,
                );
                return {
                    ...known,
                    favorites: favorite ? [chosen, ...others] : others,
                };
            }),
        );
    };

    const setFavoriteMeal = (chosen: CustomMealSummary, favorite: boolean) => {
        withLoading(BackendClient.setFavoriteMeal(chosen.id, favorite)).then(
            () =>
                setFavoriteMeals((known) =>
                    FoodUtils.withFavoriteMeal(known, chosen, favorite),
                ),
        );
    };

    const select =
        onSelect &&
        ((chosen: Food) =>
            onSelect(chosen, FoodUtils.lastPortion(chosen, foods.favorites)));

    const loadCustom = () => {
        withLoading(BackendClient.getCustomFoods()).then((custom) =>
            setFoods((known) => ({
                ...known,
                custom: custom.map((c) => c.food),
            })),
        );
    };

    /** Shows the food just created with the others, and chooses it. */
    const addCustom = (created: Food | null) => {
        if (created) {
            setFoods((known) => ({
                ...known,
                custom: [created, ...(known.custom ?? [])],
            }));
            onSelect?.(created);
        } else {
            loadCustom();
        }
    };

    /** Asked again, as it's told whole or not at all. */
    const selectMeal = (id: number) => {
        withLoading(BackendClient.getCustomMeal(id)).then(onSelectMeal);
    };

    const showList = (chosen: List) => {
        setList(chosen);
        if (chosen === "custom" && !foods.custom) {
            loadCustom();
        }
        if (chosen === "meals" && !meals) {
            withLoading(BackendClient.getCustomMeals()).then(setMeals);
        }
        // Only asked for when wanted, as they take longer
        if (chosen === "recipes" && !foods.recipes) {
            withLoading(BackendClient.getRecipes()).then((recipes) =>
                setFoods((known) => ({
                    ...known,
                    recipes: recipes.flatMap((r) => r.food ?? []),
                })),
            );
        }
    };

    return (
        <div className="dialog-fields dialog-fields-labelled">
            <Autocomplete
                freeSolo
                size="small"
                options={
                    typed.length >= MIN_QUERY && suggestions?.query === typed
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
                        favorites={foods.favorites}
                        onSelect={select}
                        onFavorite={setFavorite}
                    />
                    {results.more && (
                        <Button onClick={() => search(results.query, results)}>
                            {translate("more_foods")}
                        </Button>
                    )}
                </>
            ) : (
                <>
                    {lists.length > 1 && (
                        <Tabs
                            className="food-tabs"
                            variant="fullWidth"
                            value={list}
                            onChange={(_, value) => showList(value)}
                        >
                            {lists.map((key) => (
                                <Tab
                                    key={key}
                                    value={key}
                                    label={translate(LISTS[key][0])}
                                />
                            ))}
                        </Tabs>
                    )}
                    {(shown || shownMeals) &&
                        !shown?.length &&
                        !shownMeals?.length && (
                            <span>{translate(LISTS[list][1])}</span>
                        )}
                    {shown && (
                        <FoodOptions
                            foods={shown}
                            favorites={foods.favorites}
                            onSelect={select}
                            onFavorite={
                                list === "recipes" ? undefined : setFavorite
                            }
                        />
                    )}
                    {shownMeals && (
                        <CustomMealRows
                            meals={shownMeals}
                            onSelect={
                                onSelectMeal && ((meal) => selectMeal(meal.id))
                            }
                            action={(meal) =>
                                favoriteMeals && (
                                    <FavoriteButton
                                        favorite={favoriteMeals.some(
                                            (m) => m.id === meal.id,
                                        )}
                                        onChange={(favorite) =>
                                            setFavoriteMeal(meal, favorite)
                                        }
                                    />
                                )
                            }
                        />
                    )}
                    {list === "custom" && (
                        <div className="food-actions">
                            <Button
                                startIcon={<AddIcon />}
                                onClick={() => setCreating(true)}
                            >
                                {translate("new_custom_food")}
                            </Button>
                        </div>
                    )}
                </>
            )}
            {creating && (
                <CustomFoodModal
                    onClose={() => setCreating(false)}
                    onSaved={addCustom}
                />
            )}
        </div>
    );
}
