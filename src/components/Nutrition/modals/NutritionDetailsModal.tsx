import { DayDetailsModal } from "@/components/Health/modals/DayDetailsModal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { HealthUtils } from "@/utils/HealthUtils";
import { NutritionDay, NutritionUtils } from "@/utils/NutritionUtils";
import { useContext } from "react";
import { MacrosForm } from "./MacrosForm";

const NONE = "-";

type Props = {
    day: NutritionDay;
    onClose: () => void;
    /** The macros of the day were saved */
    onSaved: () => void;
};

/** The calories and macronutrients of a day, these to be entered or changed. */
export function NutritionDetailsModal({ day, onClose, onSaved }: Props) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const value = (v: number | null, unit: string) =>
        v == null ? NONE : `${formatNumber(v, 0)}${unit}`;
    const balance = HealthUtils.calorieBalance(day);

    return (
        <DayDetailsModal
            date={day.date}
            note={NutritionUtils.note(day, translate)}
            onClose={onClose}
            groups={[
                {
                    title: "calories",
                    metrics: [
                        [
                            "consumed_calories",
                            value(day.caloriesConsumed, " kcal"),
                        ],
                        ["active_calories", value(day.caloriesActive, " kcal")],
                        ["total_calories", value(day.caloriesTotal, " kcal")],
                        [
                            "calorie_balance",
                            balance === undefined
                                ? NONE
                                : `${balance > 0 ? "+" : balance < 0 ? "−" : ""}${value(Math.abs(balance), " kcal")}`,
                        ],
                    ],
                },
                {
                    title: "macros",
                    metrics: [],
                    footer: (
                        <MacrosForm
                            day={day}
                            onSaved={() => {
                                onSaved();
                                onClose();
                            }}
                        />
                    ),
                },
            ]}
        />
    );
}
