import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { BodyMeasurementsItem } from "@/utils/backend/models";
import {
    BodyMeasurementsUtils,
    MEASUREMENTS,
    MeasurementKey,
    MAX_MEASUREMENT,
} from "@/utils/BodyMeasurementsUtils";
import { Button, TextField } from "@mui/material";
import { DatePicker } from "@mui/x-date-pickers/DatePicker";
import { useContext, useState } from "react";

type Props = {
    /** Every entry, newest first */
    entries: BodyMeasurementsItem[];
    /** The entry to edit; a new one without it */
    entry?: BodyMeasurementsItem;
    onClose: () => void;
    onSaved: () => void;
};

/** The text of each field, empty those not measured. */
type Form = Record<MeasurementKey, string>;

const formOf = (entry: BodyMeasurementsItem | undefined): Form => {
    const text = (key: MeasurementKey) => String(entry?.[key] ?? "");
    return {
        neck: text("neck"),
        chest: text("chest"),
        waist: text("waist"),
        hips: text("hips"),
        arm: text("arm"),
        thigh: text("thigh"),
    };
};

/** Adds the measurements of a day, or edits them. */
export function BodyMeasurementsEditModal({
    entries,
    entry,
    onClose,
    onSaved,
}: Props) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [date, setDate] = useState(() =>
        entry ? new Date(entry.date * 1000) : new Date(),
    );
    const [form, setForm] = useState(() =>
        formOf(entry ?? BodyMeasurementsUtils.entryOf(entries, date)),
    );

    const isInvalid = (key: MeasurementKey) =>
        form[key] != "" && !BodyMeasurementsUtils.isValid(form[key]);
    const canSave =
        !isNaN(date.getTime()) &&
        MEASUREMENTS.some(({ key }) => form[key] != "") &&
        !MEASUREMENTS.some(({ key }) => isInvalid(key));

    // A day has a single entry: that of the new day is loaded, so saving doesn't lose its values
    const onDateChange = (value: Date | null) => {
        if (value == null) return;
        setDate(value);
        const existing = BodyMeasurementsUtils.entryOf(entries, value);
        if (existing) {
            setForm(formOf(existing));
        } else if (BodyMeasurementsUtils.entryOf(entries, date)) {
            // Those shown were of the previous day
            setForm(formOf(undefined));
        }
    };

    const onSave = () => {
        const value = (key: MeasurementKey) =>
            form[key] == "" ? null : Number(form[key]);
        withLoading(
            BackendClient.saveBodyMeasurements({
                date: Math.floor(date.getTime() / 1000),
                neck: value("neck"),
                chest: value("chest"),
                waist: value("waist"),
                hips: value("hips"),
                arm: value("arm"),
                thigh: value("thigh"),
            }),
        ).then(() => {
            onSaved();
            onClose();
        });
    };

    // The last value of the measurement, as a hint
    const lastValue = (key: MeasurementKey) => {
        const last = entries.find((e) => e[key] != null)?.[key];
        return last == null ? undefined : formatNumber(last, 1);
    };

    return (
        <Modal
            onClose={onClose}
            header={
                <span>{translate(entry ? "edit_entry" : "add_entry")}</span>
            }
            body={
                <>
                    <div className="dialog-fields dialog-fields-labelled">
                        <DatePicker
                            label={translate("date")}
                            value={date}
                            disabled={entry !== undefined}
                            disableFuture
                            onChange={onDateChange}
                            slotProps={{
                                textField: { size: "small", fullWidth: true },
                            }}
                        />
                        {MEASUREMENTS.map(({ key, label }) => (
                            <TextField
                                key={key}
                                label={`${translate(label)} (cm)`}
                                error={isInvalid(key)}
                                type="number"
                                size="small"
                                fullWidth
                                value={form[key]}
                                placeholder={lastValue(key)}
                                slotProps={{
                                    htmlInput: {
                                        className: "no-spinner",
                                        inputMode: "decimal",
                                        min: 0,
                                        max: MAX_MEASUREMENT,
                                        step: 0.1,
                                    },
                                }}
                                onChange={(e) => {
                                    const { value } = e.target;
                                    setForm((prev) => ({
                                        ...prev,
                                        [key]: value,
                                    }));
                                }}
                            />
                        ))}
                    </div>
                    <hr />
                    <Button
                        variant="contained"
                        className="full-width-button"
                        disabled={!canSave}
                        onClick={onSave}
                    >
                        {translate("save")}
                    </Button>
                </>
            }
        />
    );
}
