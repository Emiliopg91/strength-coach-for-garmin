import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { Food, RecipeIngredient } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { openableRow } from "@/utils/RowUtils";
import AddIcon from "@mui/icons-material/Add";
import CloseIcon from "@mui/icons-material/Close";
import { Button, IconButton } from "@mui/material";
import { ReactNode, useContext, useState } from "react";
import { FoodAmount } from "./FoodAmount";
import { FoodPicker } from "./FoodPicker";
import { Nutrients } from "./Nutrients";

type Props = {
    foods: RecipeIngredient[];
    onChange: (foods: RecipeIngredient[]) => void;
    /** Whether a food to add is being chosen */
    picking: boolean;
    onPicking: (picking: boolean) => void;
    /** Whether recipes can be added too */
    recipes?: boolean;
    /** Translation keys */
    labels: { title: string; add: string; remove: string };
    /** The form the list is in, not shown while a food or its amount is chosen */
    children: (list: ReactNode) => ReactNode;
};

/** The foods of a recipe or of a meal of the user with their amounts, to add, change or remove them. */
export function FoodListEditor({
    foods,
    onChange,
    picking,
    onPicking,
    recipes,
    labels,
    children,
}: Props) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    // The food whose amount is being entered, with its position if it is in the list already
    const [chosen, setChosen] = useState<{
        food: Food;
        index?: number;
    }>();
    const editing = chosen?.index !== undefined && foods[chosen.index];

    const setFood = (item: RecipeIngredient, index?: number) => {
        onChange(
            index === undefined
                ? [...foods, item]
                : foods.map((old, i) => (i === index ? item : old)),
        );
        setChosen(undefined);
        onPicking(false);
    };

    if (!chosen && !picking) {
        return children(
            <section>
                <strong>{translate(labels.title)}</strong>
                {foods.map((item, index) => {
                    const { food, quantity } = item;
                    const serving = FoodUtils.ingredientServing(item);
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
                                title={translate(labels.remove)}
                                aria-label={translate(labels.remove)}
                                onClick={(e) => {
                                    // Not to change its amount too
                                    e.stopPropagation();
                                    onChange(
                                        foods.filter((_, i) => i !== index),
                                    );
                                }}
                            >
                                <CloseIcon fontSize="small" />
                            </IconButton>
                        </div>
                    );
                })}
                <Button startIcon={<AddIcon />} onClick={() => onPicking(true)}>
                    {translate(labels.add)}
                </Button>
            </section>,
        );
    }

    return (
        <>
            {chosen && (
                <FoodAmount
                    food={chosen.food}
                    initial={editing || undefined}
                    onBack={() => setChosen(undefined)}
                    onAdd={(serving, quantity) =>
                        setFood(
                            { food: chosen.food, serving, quantity },
                            chosen.index,
                        )
                    }
                />
            )}
            {picking && (
                <div hidden={chosen !== undefined}>
                    <FoodPicker
                        recipes={recipes}
                        onSelect={(food) => setChosen({ food })}
                    />
                    <div className="food-actions">
                        <Button onClick={() => onPicking(false)}>
                            {translate("cancel")}
                        </Button>
                    </div>
                </div>
            )}
        </>
    );
}
