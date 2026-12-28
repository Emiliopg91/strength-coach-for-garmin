import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { FoodDay, LoggedFood } from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { Button } from "@mui/material";
import { useContext, useState } from "react";
import { Nutrients } from "../Nutrients";
import { QuantityField } from "../QuantityField";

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
    // Without the noise of the decimals
    const initial = String(Math.round(food.quantity * 10000) / 10000);
    const [text, setText] = useState(initial);
    const quantity = serving
        ? FoodUtils.parseQuantity(text, serving)
        : undefined;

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
                        <QuantityField
                            serving={serving}
                            text={text}
                            onChange={setText}
                        />
                    )}
                    <Nutrients
                        nutrients={
                            serving && quantity !== undefined
                                ? FoodUtils.nutrients(serving, quantity)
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
                                    quantity === undefined || text === initial
                                }
                                onClick={() =>
                                    quantity !== undefined &&
                                    run(
                                        BackendClient.updateLoggedFood(
                                            date,
                                            food.logId,
                                            quantity,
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
