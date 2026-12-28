import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { FoodDay, LoggedFood } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { Button, TextField } from "@mui/material";
import { useContext, useState } from "react";
import { Nutrients } from "../Nutrients";

type Props = {
    /** Local midnight of the day, Unix seconds */
    date: number;
    food: LoggedFood;
    onClose: () => void;
    /** With the day as it is left, if known */
    onChanged: (day?: FoodDay | null) => void;
};

/** A food logged in Connect, to change its amount or delete it. */
export function LoggedFoodModal({ date, food, onClose, onChanged }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const { serving } = food;
    const initial = serving
        ? String(FoodUtils.amount(serving, food.quantity))
        : "";
    const [text, setText] = useState(initial);
    const amount = FoodUtils.parseAmount(text);

    const run = (change: Promise<FoodDay | null | void>) => {
        withLoading(change).then((day) => {
            onChanged(day ?? undefined);
            onClose();
        });
    };

    return (
        <Modal
            size="xs"
            onClose={onClose}
            header={<span>{food.name || translate("quick_calories")}</span>}
            body={
                <div className="dialog-fields dialog-fields-labelled">
                    {serving && (
                        <TextField
                            autoFocus
                            size="small"
                            label={`${translate("food_amount")} (${FoodUtils.unit(serving)})`}
                            value={text}
                            error={amount === undefined}
                            slotProps={{ htmlInput: { inputMode: "decimal" } }}
                            onChange={(e) => setText(e.target.value)}
                        />
                    )}
                    <Nutrients
                        nutrients={
                            serving && amount !== undefined
                                ? FoodUtils.nutrients(serving, amount)
                                : food.nutrients
                        }
                    />
                    <div className="food-actions">
                        <Button
                            color="error"
                            onClick={() =>
                                run(
                                    BackendClient.deleteLoggedFood(
                                        date,
                                        food.logId,
                                    ),
                                )
                            }
                        >
                            {translate("delete")}
                        </Button>
                        {serving && (
                            <Button
                                variant="contained"
                                disabled={
                                    amount === undefined || text === initial
                                }
                                onClick={() =>
                                    amount !== undefined &&
                                    run(
                                        BackendClient.updateLoggedFood(
                                            date,
                                            food.logId,
                                            amount / serving.units,
                                        ),
                                    )
                                }
                            >
                                {translate("save")}
                            </Button>
                        )}
                    </div>
                </div>
            }
        />
    );
}
