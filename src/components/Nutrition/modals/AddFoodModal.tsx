import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import {
    CustomMeal,
    Food,
    FoodDay,
    FoodMeal,
    FoodPortion,
} from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { Button } from "@mui/material";
import { useContext, useState } from "react";
import { CustomMealReview } from "../CustomMealReview";
import { FoodAmount } from "../FoodAmount";
import { FoodPicker } from "../FoodPicker";
import { QuickAddForm } from "../QuickAddForm";

type Props = {
    /** Local midnight of the day, Unix seconds */
    date: number;
    meal: FoodMeal;
    onClose: () => void;
    /** With the day as it is left, if known */
    onAdded: (day: FoodDay | null) => void;
};

/** Searches the food database of Connect, or picks a usual food, one of the user, one of their meals or a recipe, to log it in a meal, or some calories without a food. */
export function AddFoodModal({ date, meal, onClose, onAdded }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [chosen, setChosen] = useState<{ food: Food; last?: FoodPortion }>();
    const food = chosen?.food;
    const [quick, setQuick] = useState(false);
    const [custom, setCustom] = useState<CustomMeal>();

    const add = (logged: Promise<FoodDay | null>) => {
        withLoading(logged).then((day) => {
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
            actions={
                food || quick || custom ? undefined : (
                    <Button onClick={() => setQuick(true)}>
                        {translate("quick_add")}
                    </Button>
                )
            }
            body={
                <>
                    {food && (
                        <FoodAmount
                            food={food}
                            initial={chosen.last}
                            onBack={() => setChosen(undefined)}
                            onAdd={(serving, quantity) =>
                                add(
                                    BackendClient.logFood(
                                        date,
                                        meal.id,
                                        food,
                                        serving,
                                        quantity,
                                    ),
                                )
                            }
                        />
                    )}
                    {quick && (
                        <QuickAddForm
                            onBack={() => setQuick(false)}
                            onAdd={(name, nutrients) =>
                                add(
                                    BackendClient.quickAddFood(
                                        date,
                                        meal.id,
                                        name,
                                        nutrients,
                                    ),
                                )
                            }
                        />
                    )}
                    {custom?.id != null && (
                        <CustomMealReview
                            meal={custom}
                            onBack={() => setCustom(undefined)}
                            onAdd={(foods) =>
                                custom.id != null &&
                                add(
                                    BackendClient.logCustomMeal(
                                        date,
                                        meal.id,
                                        custom.id,
                                        foods,
                                    ),
                                )
                            }
                        />
                    )}
                    {/* Kept, to go back to the same search */}
                    <div
                        hidden={
                            food !== undefined || quick || custom !== undefined
                        }
                    >
                        <FoodPicker
                            log={{ date, meal: meal.id }}
                            onSelect={(food, last) => setChosen({ food, last })}
                            onSelectMeal={setCustom}
                        />
                    </div>
                </>
            }
        />
    );
}
