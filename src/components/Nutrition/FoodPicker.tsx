import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { FoodLists } from "@/hooks/useFoodLists";
import { BackendClient } from "@/utils/backend/client";
import {
    CustomMeal,
    CustomMealSummary,
    Favorites,
    Food,
    FoodPage,
    FoodPortion,
} from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { openableRow } from "@/utils/RowUtils";
import AddIcon from "@mui/icons-material/Add";
import { Autocomplete, Button, Tab, Tabs, TextField } from "@mui/material";
import { useContext, useEffect, useRef, useState } from "react";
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
                // Only the favorites and the recent ones have it
                const last = FoodUtils.lastPortion(food, [food]);
                const serving =
                    food.servings.find((s) => s.id === last?.serving) ??
                    FoodUtils.defaultServing(food.servings);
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
                                    last
                                        ? FoodUtils.amountText(
                                              serving,
                                              last.quantity,
                                              formatNumber,
                                              translate,
                                          )
                                        : FoodUtils.servingName(
                                              serving,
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
                                last?.quantity ?? 1,
                            )}
                        />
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
     * With it, the food is going to be logged in a meal: its recent foods, undefined until they are known, and the
     * recipes can be chosen too, and not only the favorites and the foods of the user. The `lists` already known aren't
     * asked again.
     */
    log?: {
        recent?: Food[];
        lists: FoodLists;
        /** A food of the user was created */
        onCreated: () => void;
    };
    /** With the portion last logged of a favorite or a recent one. Without it, the foods are only shown, to mark the favorites */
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
    // Those asked or changed here, over those already known
    const [own, setOwn] = useState<FoodLists>({});
    const known: FoodLists = { ...log?.lists, ...own };
    const changeFavorites = (change: (known?: Favorites) => Favorites) =>
        setOwn((mine) => ({
            ...mine,
            favorites: change(mine.favorites ?? log?.lists.favorites),
        }));
    const { favorites } = known;
    // Not where a meal can't be chosen
    const showsMeals = log !== undefined || onSelect === undefined;
    const shownMeals =
        list === "meals"
            ? known.meals
            : list === "favorites" && showsMeals
              ? favorites?.meals
              : undefined;
    const shown = {
        recent: log?.recent,
        favorites: favorites?.foods,
        custom: known.custom,
        meals: undefined,
        recipes: known.recipes,
    }[list];
    const [creating, setCreating] = useState(false);
    const [results, setResults] = useState<FoodPage & { query: string }>();
    const typed = query.trim();

    const asksFavorites = useRef(favorites === undefined);
    useEffect(() => {
        if (!asksFavorites.current) {
            return;
        }
        let current = true;
        BackendClient.getFavorites()
            .then((found) => {
                if (current) {
                    setOwn((mine) => ({ ...mine, favorites: found }));
                }
            })
            .catch(() => console.warn("Could not get the favorites"));
        return () => {
            current = false;
        };
    }, []);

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
        const portion = FoodUtils.lastPortion(chosen, [chosen]) ?? {
            serving: FoodUtils.defaultServing(chosen.servings).id,
            quantity: 1,
        };
        withLoading(
            BackendClient.setFavoriteFood(chosen, portion, favorite),
        ).then(() =>
            changeFavorites((known) =>
                FoodUtils.withFavoriteFood(
                    known,
                    { ...chosen, last: portion },
                    favorite,
                ),
            ),
        );
    };

    const setFavoriteMeal = (chosen: CustomMealSummary, favorite: boolean) => {
        withLoading(BackendClient.setFavoriteMeal(chosen.id, favorite)).then(
            () =>
                changeFavorites((known) => ({
                    foods: known?.foods ?? [],
                    meals: FoodUtils.withFavoriteMeal(
                        known?.meals,
                        chosen,
                        favorite,
                    ),
                })),
        );
    };

    const select =
        onSelect &&
        ((chosen: Food) =>
            onSelect(
                chosen,
                FoodUtils.lastPortion(chosen, [chosen]) ??
                    FoodUtils.lastPortion(chosen, favorites?.foods),
            ));

    const loadCustom = () => {
        withLoading(BackendClient.getCustomFoods()).then((custom) =>
            setOwn((mine) => ({ ...mine, custom: custom.map((c) => c.food) })),
        );
    };

    /** Shows the food just created with the others, and chooses it. */
    const addCustom = (created: Food | null) => {
        log?.onCreated();
        if (created) {
            setOwn((mine) => ({
                ...mine,
                custom: [created, ...(mine.custom ?? log?.lists.custom ?? [])],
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
        if (chosen === "custom" && !known.custom) {
            loadCustom();
        }
        if (chosen === "meals" && !known.meals) {
            withLoading(BackendClient.getCustomMeals()).then((meals) =>
                setOwn((mine) => ({ ...mine, meals })),
            );
        }
        if (chosen === "recipes" && !known.recipes) {
            withLoading(BackendClient.getRecipes()).then((recipes) =>
                setOwn((mine) => ({
                    ...mine,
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
                        favorites={favorites?.foods}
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
                            foods={FoodUtils.byName(shown)}
                            favorites={favorites?.foods}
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
                                favorites && (
                                    <FavoriteButton
                                        favorite={favorites.meals.some(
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
