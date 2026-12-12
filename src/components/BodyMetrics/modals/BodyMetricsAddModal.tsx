import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BackendClient } from "@/utils/backend/client";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BodyMetricListItem } from "@/utils/backend/models";
import { useContext, useState } from "react";
import { Box, Button, TextField } from "@mui/material";
import { DatePicker } from "@mui/x-date-pickers/DatePicker";
import { Modal } from "@/components/Dialogs/Modal";

type Props = {
    latest: BodyMetricListItem | undefined;
    onClose: () => void;
};

type BodyMetricsListItemForm = Omit<
    BodyMetricListItem,
    "date" | "weight" | "fatRatio" | "muscleMass" | "waterRatio"
> & {
    date: Date;
    weight: string;
    fatRatio: string;
    muscleMass: string;
    waterRatio: string;
};

type NumericField = Exclude<keyof BodyMetricsListItemForm, "date">;

export function BodyMetricsAddModal({ latest, onClose }: Props) {
    const { translate, toKg, fromKg, getWeightUnit } =
        useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [data, setData] = useState<BodyMetricsListItemForm>(
        latest
            ? {
                  date: new Date(),
                  weight: String(Math.round(fromKg(latest.weight) * 10) / 10),
                  fatRatio: String(latest.fatRatio),
                  muscleMass: String(
                      Math.round(fromKg(latest.muscleMass) * 10) / 10,
                  ),
                  waterRatio: String(latest.waterRatio),
              }
            : {
                  date: new Date(),
                  fatRatio: "0",
                  muscleMass: "0",
                  waterRatio: "0",
                  weight: "0",
              },
    );

    const isInvalid = (prop: NumericField) => data[prop] == "";
    const hasErrors = (
        ["weight", "fatRatio", "muscleMass", "waterRatio"] as NumericField[]
    ).some(isInvalid);

    // Invalid input is reverted on the spot. The DOM value is reset by hand because a
    // number input reports "" for things like "-", which React would not overwrite
    const onNumberChange = (
        e: React.ChangeEvent<HTMLInputElement>,
        prop: NumericField,
        max: number,
    ) => {
        const value = parseFloat(e.target.value);
        if (e.target.validity.badInput || value < 0 || value > max) {
            e.target.value = data[prop];
            return;
        }
        setData((prev) => ({ ...prev, [prop]: e.target.value }));
    };

    const onSave = () => {
        withLoading(
            BackendClient.addBodyMeasures({
                date: Math.floor(data.date.getTime() / 1000),
                weight: toKg(parseFloat(data.weight)),
                fatRatio: parseFloat(data.fatRatio),
                muscleMass: toKg(parseFloat(data.muscleMass)),
                waterRatio: parseFloat(data.waterRatio),
            }),
        ).then(() => {
            onClose();
        });
    };

    const numberField = (prop: NumericField, label: string, max: number) => (
        <TextField
            label={label}
            error={isInvalid(prop)}
            type="number"
            size="small"
            fullWidth
            value={data[prop]}
            slotProps={{
                htmlInput: {
                    className: "no-spinner",
                    inputMode: "decimal",
                    min: 0,
                    max,
                    step: 0.1,
                },
            }}
            onChange={(e: React.ChangeEvent<HTMLInputElement>) =>
                onNumberChange(e, prop, max)
            }
        />
    );

    return (
        <Modal
            onClose={onClose}
            header={<span>{translate("add_entry")}</span>}
            body={
                <>
                    <Box
                        sx={{
                            display: "flex",
                            flexDirection: "column",
                            gap: 2,
                            pt: 1,
                        }}
                    >
                        <DatePicker
                            label={translate("date")}
                            value={data.date}
                            onChange={(value) => {
                                if (value != null) {
                                    setData((prev) => ({
                                        ...prev,
                                        date: value,
                                    }));
                                }
                            }}
                            slotProps={{
                                textField: { size: "small", fullWidth: true },
                            }}
                        />
                        {numberField(
                            "weight",
                            translate("weight") + " (" + getWeightUnit() + ")",
                            999,
                        )}
                        {numberField("fatRatio", translate("fat_ratio"), 100)}
                        {numberField(
                            "muscleMass",
                            translate("muscle_mass") +
                                " (" +
                                getWeightUnit() +
                                ")",
                            999,
                        )}
                        {numberField(
                            "waterRatio",
                            translate("water_ratio"),
                            100,
                        )}
                    </Box>
                    <hr />
                    <div>
                        <Button
                            id="save-measure-button"
                            variant="contained"
                            className="full-width-button"
                            disabled={hasErrors}
                            onClick={onSave}
                        >
                            {translate("save")}
                        </Button>
                    </div>
                </>
            }
        />
    );
}
