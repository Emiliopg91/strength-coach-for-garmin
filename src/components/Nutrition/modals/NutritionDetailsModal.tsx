import { DayDetailsModal } from "@/components/Health/modals/DayDetailsModal";
import { AssistantContext } from "@/context/AssistantContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useFoodDay } from "@/hooks/useFoodDay";
import { NutritionDay, NutritionUtils } from "@/utils/NutritionUtils";
import AutoAwesomeIcon from "@mui/icons-material/AutoAwesome";
import { IconButton, Tooltip } from "@mui/material";
import { format } from "date-fns";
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
    const { translate, formatDate } = useContext(I18nSettingsContext);
    const assistant = useContext(AssistantContext);
    const [food, onFoodChanged] = useFoodDay(day.date);

    // The panel of the assistant opens under the dialogs, so this one closes
    const askAssistant = () => {
        assistant.askAbout({
            kind: "nutrition",
            id: format(new Date(day.date * 1000), "yyyy-MM-dd"),
            label: `${translate("nutrition")} · ${formatDate(day.date)}`,
        });
        onClose();
    };

    return (
        <DayDetailsModal
            size="md"
            date={day.date}
            note={NutritionUtils.note(day, translate)}
            onClose={onClose}
            actions={
                assistant.available ? (
                    <Tooltip title={translate("assistant_ask_about")}>
                        <IconButton
                            aria-label={translate("assistant_ask_about")}
                            onClick={askAssistant}
                        >
                            <AutoAwesomeIcon />
                        </IconButton>
                    </Tooltip>
                ) : undefined
            }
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
