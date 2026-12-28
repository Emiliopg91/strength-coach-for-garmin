import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { Food, FoodDay, FoodMeal } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { useContext, useState } from "react";
import { FoodAmount } from "../FoodAmount";
import { FoodPicker } from "../FoodPicker";

type Props = {
    /** Local midnight of the day, Unix seconds */
    date: number;
    meal: FoodMeal;
    onClose: () => void;
    /** With the day as it is left, if known */
    onAdded: (day: FoodDay | null) => void;
};

/** Searches the food database of Connect, or picks a usual food or a recipe, to log it in a meal. */
export function AddFoodModal({ date, meal, onClose, onAdded }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [food, setFood] = useState<Food>();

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
                <>
                    {food && (
                        <FoodAmount
                            food={food}
                            onBack={() => setFood(undefined)}
                            onAdd={(serving, quantity) =>
                                add(food, serving, quantity)
                            }
                        />
                    )}
                    {/* Kept, to go back to the same search */}
                    <div hidden={food !== undefined}>
                        <FoodPicker
                            log={{ date, meal: meal.id }}
                            onSelect={setFood}
                        />
                    </div>
                </>
            }
        />
    );
}
