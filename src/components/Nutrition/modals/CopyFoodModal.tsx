import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useFoodDay } from "@/hooks/useFoodDay";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { FoodDay, FoodMeal } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { Button, Checkbox, MenuItem, TextField } from "@mui/material";
import { DatePicker } from "@mui/x-date-pickers/DatePicker";
import { isValid, startOfDay, subDays } from "date-fns";
import { useContext, useState } from "react";
import { Nutrients } from "../Nutrients";

type Props = {
    /** Local midnight of the day, Unix seconds */
    date: number;
    meal: FoodMeal;
    /** Whether `meal` is copied to another one, or another one to it */
    direction: "to" | "from";
    onClose: () => void;
    /** Food was added to the day `date`, given as it is left if known */
    onChanged: (day: FoodDay | null) => void;
};

/** Copies the food chosen of a meal, all by default, to another one of the same or another day, or the other way around. */
export function CopyFoodModal(props: Props) {
    const { date, direction, onClose } = props;
    const { translate, formatDate } = useContext(I18nSettingsContext);
    const today = startOfDay(new Date());
    const [day, setDay] = useState<Date | null>(() =>
        direction == "to" ? today : subDays(new Date(date * 1000), 1),
    );
    // Ids of the food not to copy, here to keep them when the day changes
    const [excluded, setExcluded] = useState<ReadonlySet<string>>(new Set());
    const toggle = (logId: string) => {
        const next = new Set(excluded);
        if (!next.delete(logId)) {
            next.add(logId);
        }
        setExcluded(next);
    };
    const valid = day != null && isValid(day) && day <= today;
    const other = valid ? startOfDay(day).getTime() / 1000 : undefined;

    return (
        <Modal
            size="sm"
            onClose={onClose}
            header={
                <span>
                    {translate(
                        direction == "to" ? "copy_food_to" : "copy_food_from",
                    )}{" "}
                    · {FoodUtils.mealName(props.meal, translate)} ·{" "}
                    {formatDate(date)}
                </span>
            }
            body={
                <div className="dialog-fields dialog-fields-labelled">
                    <DatePicker
                        label={translate("date")}
                        value={day}
                        disableFuture
                        onChange={setDay}
                        slotProps={{
                            textField: { size: "small", fullWidth: true },
                        }}
                    />
                    {other !== undefined && (
                        // Apart for each day, not to take the meals of one for those of another
                        <OtherMeal
                            key={other}
                            {...props}
                            other={other}
                            excluded={excluded}
                            onToggle={toggle}
                        />
                    )}
                </div>
            }
        />
    );
}

/** Chooses the meal of the day at `other` and shows what is copied. */
function OtherMeal({
    date,
    meal,
    direction,
    onClose,
    onChanged,
    other,
    excluded,
    onToggle,
}: Props & {
    other: number;
    excluded: ReadonlySet<string>;
    onToggle: (logId: string) => void;
}) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [food] = useFoodDay(other);
    const [chosen, setChosen] = useState<number>();

    // Not to itself
    const meals = (food?.meals ?? []).filter(
        (m) => other != date || m.id != meal.id,
    );
    const otherMeal =
        meals.find((m) => m.id == (chosen ?? meal.id)) ?? meals.at(0);
    const source = direction == "to" ? meal : otherMeal;
    const selected = (source?.foods ?? []).filter(
        (f) => !excluded.has(f.logId),
    );

    const copy = (otherId: number) => {
        const ids = selected.map((f) => f.logId);
        const copied =
            direction == "to"
                ? BackendClient.copyLoggedFoods(date, ids, other, otherId)
                : BackendClient.copyLoggedFoods(other, ids, date, meal.id);
        withLoading(copied).then((day) => {
            if (direction == "from" || other == date) {
                onChanged(day);
            }
            onClose();
        });
    };

    return (
        <>
            <TextField
                select
                size="small"
                fullWidth
                label={translate("meal")}
                value={otherMeal?.id ?? ""}
                disabled={!otherMeal}
                onChange={(e) => setChosen(Number(e.target.value))}
            >
                {meals.map((m) => (
                    <MenuItem key={m.id} value={m.id}>
                        {FoodUtils.mealName(m, translate)}
                    </MenuItem>
                ))}
            </TextField>
            {source && source.foods.length == 0 && (
                <p className="food-meals-hint">{translate("empty_meal")}</p>
            )}
            {source && source.foods.length > 0 && (
                <div>
                    {source.foods.map((f) => (
                        <label key={f.logId} className="food-row food-choice">
                            <Checkbox
                                size="small"
                                checked={!excluded.has(f.logId)}
                                onChange={() => onToggle(f.logId)}
                            />
                            <span className="food-name">
                                {f.name || translate("quick_calories")}
                                {f.brand && <small>{f.brand}</small>}
                            </span>
                            <span className="food-amount">
                                {f.serving &&
                                    FoodUtils.amountText(
                                        f.serving,
                                        f.quantity,
                                        formatNumber,
                                        translate,
                                    )}
                            </span>
                        </label>
                    ))}
                    <div className="food-row">
                        <Nutrients
                            nutrients={FoodUtils.sum(
                                selected.map((f) => f.nutrients),
                            )}
                        />
                    </div>
                </div>
            )}
            <div className="food-actions">
                <Button
                    variant="contained"
                    disabled={!otherMeal || selected.length == 0}
                    onClick={() => otherMeal && copy(otherMeal.id)}
                >
                    {translate("copy_food")}
                </Button>
            </div>
        </>
    );
}
