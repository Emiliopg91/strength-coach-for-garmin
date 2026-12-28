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
import { Autocomplete, Button, MenuItem, TextField } from "@mui/material";
import { useContext, useEffect, useState } from "react";
import { Nutrients } from "../Nutrients";

/** Letters typed from which searches are suggested. */
const MIN_QUERY = 2;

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
    const [text, setText] = useState(String(serving.units));
    const amount = FoodUtils.parseAmount(text);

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
                        setText(String(chosen.units));
                    }
                }}
            >
                {food.servings.map((s) => (
                    <MenuItem key={s.id} value={s.id}>
                        {formatNumber(s.units, 2, 0)} {FoodUtils.unit(s)}
                    </MenuItem>
                ))}
            </TextField>
            <TextField
                autoFocus
                size="small"
                label={`${translate("food_amount")} (${FoodUtils.unit(serving)})`}
                value={text}
                error={amount === undefined}
                slotProps={{ htmlInput: { inputMode: "decimal" } }}
                onChange={(e) => setText(e.target.value)}
            />
            <Nutrients nutrients={FoodUtils.nutrients(serving, amount ?? 0)} />
            <div className="food-actions">
                <Button onClick={onBack}>{translate("cancel")}</Button>
                <Button
                    variant="contained"
                    disabled={amount === undefined}
                    onClick={() =>
                        amount !== undefined &&
                        onAdd(serving.id, amount / serving.units)
                    }
                >
                    {translate("add")}
                </Button>
            </div>
        </div>
    );
}

/** Some foods to choose from, under their title, if any. */
function FoodOptions({
    title,
    foods,
    onSelect,
}: {
    title?: string;
    foods: Food[];
    onSelect: (food: Food) => void;
}) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    return (
        <section>
            {title && <strong>{translate(title)}</strong>}
            {foods.map((food) => {
                const serving = FoodUtils.defaultServing(food.servings);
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
                                    `${formatNumber(serving.units, 2, 0)} ${FoodUtils.unit(serving)}`,
                                ]
                                    .filter(Boolean)
                                    .join(" · ")}
                            </small>
                        </span>
                        <Nutrients nutrients={serving.nutrients} />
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
                                    onSelect={setFood}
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
                            (
                                [
                                    ["recent_foods", usual?.recent],
                                    ["favorite_foods", usual?.favorites],
                                ] as const
                            ).map(
                                ([title, foods]) =>
                                    foods &&
                                    foods.length > 0 && (
                                        <FoodOptions
                                            key={title}
                                            title={title}
                                            foods={foods}
                                            onSelect={setFood}
                                        />
                                    ),
                            )
                        )}
                    </div>
                )
            }
        />
    );
}
