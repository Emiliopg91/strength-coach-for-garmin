import { DayDetailsModal } from "@/components/Health/modals/DayDetailsModal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useFoodDay } from "@/hooks/useFoodDay";
import { NutritionDay, NutritionUtils } from "@/utils/NutritionUtils";
import { useContext } from "react";
import { DayTotals } from "../DayTotals";
import { FoodMeals } from "../FoodMeals";

type Props = {
    day: NutritionDay;
    onClose: () => void;
    /** The macros of the day were saved */
    onSaved: () => void;
};

/**
 * The calories and macronutrients of a day, these to be entered or changed, and its meals if the food
 * is logged in Connect.
 */
export function NutritionDetailsModal({ day, onClose, onSaved }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const [food, onFoodChanged] = useFoodDay(day.date);

    return (
        <DayDetailsModal
            size="md"
            date={day.date}
            note={NutritionUtils.note(day, translate)}
            onClose={onClose}
        >
            <DayTotals
                day={day}
                goals={food?.goals}
                hint={
                    food && day.macrosEntered
                        ? translate("macros_entered_meals")
                        : undefined
                }
                onSaved={() => {
                    onSaved();
                    onClose();
                }}
            />
            {food && (
                <FoodMeals
                    date={day.date}
                    meals={food.meals}
                    onChanged={onFoodChanged}
                />
            )}
        </DayDetailsModal>
    );
}
