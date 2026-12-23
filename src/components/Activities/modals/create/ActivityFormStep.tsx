import { useContext, useState } from "react";
import {
    Button,
    FormControl,
    InputLabel,
    MenuItem,
    Select,
    TextField,
} from "@mui/material";
import AddIcon from "@mui/icons-material/Add";
import { DateTimePicker } from "@mui/x-date-pickers/DateTimePicker";
import { RepetitionsField } from "@/components/Fields/RepetitionsField";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import {
    NewActivityForm,
    NewActivityUtils,
    NewSetForm,
} from "@/utils/NewActivityUtils";
import { NewSetRow } from "./NewSetRow";

type Props = {
    initial: NewActivityForm;
    onSaved: () => void;
};

/** Data and sets of the activity being registered. */
export function ActivityFormStep({ initial, onSaved }: Props) {
    const { translate, toKg } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [form, setForm] = useState(initial);
    const positions = NewActivityUtils.positions(form.sets);
    const full = form.sets.length >= NewActivityUtils.MAX_SETS;

    const update = (changes: Partial<NewActivityForm>) =>
        setForm((prev) => ({ ...prev, ...changes }));

    const updateSets = (change: (sets: NewSetForm[]) => NewSetForm[]) =>
        setForm((prev) => ({ ...prev, sets: change(prev.sets) }));

    const save = () => {
        withLoading(
            BackendClient.createActivity(
                NewActivityUtils.toBackend(form, toKg),
            ),
        ).then(onSaved);
    };

    const scale = (field: "rpe" | "feeling", values: number[]) => (
        <FormControl fullWidth size="small">
            <InputLabel id={`new-activity-${field}`}>
                {translate(field)}
            </InputLabel>
            <Select
                labelId={`new-activity-${field}`}
                label={translate(field)}
                value={form[field] ?? ""}
                onChange={(e) =>
                    update({
                        // The option without value is an empty text
                        [field]:
                            String(e.target.value) == ""
                                ? null
                                : Number(e.target.value),
                    })
                }
            >
                <MenuItem value="">-</MenuItem>
                {values.map((value) => (
                    <MenuItem key={value} value={value}>
                        {`${value} - ${translate(`${field}_${value}`)}`}
                    </MenuItem>
                ))}
            </Select>
        </FormControl>
    );

    return (
        <>
            <div className="new-activity-fields">
                <TextField
                    label={translate("name")}
                    size="small"
                    fullWidth
                    error={form.name.trim() == ""}
                    value={form.name}
                    onChange={(e) => update({ name: e.target.value })}
                />
                <div className="new-activity-fields-row">
                    <DateTimePicker
                        label={translate("activity_start")}
                        value={form.start}
                        disableFuture
                        onChange={(start) => {
                            if (start != null) {
                                update({ start });
                            }
                        }}
                        slotProps={{
                            textField: { size: "small", fullWidth: true },
                        }}
                    />
                    <RepetitionsField
                        label="duration_minutes"
                        allowEmpty
                        min={1}
                        error={!form.minutes}
                        value={form.minutes}
                        onChange={(minutes) => update({ minutes })}
                        className="new-activity-duration"
                    />
                </div>
                <div className="new-activity-fields-row">
                    {scale(
                        "rpe",
                        Array.from({ length: 10 }, (_, i) => i + 1),
                    )}
                    {scale(
                        "feeling",
                        Array.from({ length: 5 }, (_, i) => i),
                    )}
                </div>
                <TextField
                    label={translate("notes")}
                    size="small"
                    fullWidth
                    value={form.notes}
                    onChange={(e) => update({ notes: e.target.value })}
                />
            </div>
            <hr />
            <div className="new-activity-sets">
                {form.sets.map((set, idx) => (
                    <NewSetRow
                        key={set.key}
                        position={positions[idx]}
                        set={set}
                        canDuplicate={!full}
                        onChange={(changed) =>
                            updateSets((sets) =>
                                sets.map((s) =>
                                    s.key == set.key ? changed : s,
                                ),
                            )
                        }
                        onDuplicate={() =>
                            updateSets((sets) =>
                                NewActivityUtils.duplicate(sets, set.key),
                            )
                        }
                        onDelete={() =>
                            updateSets((sets) =>
                                sets.filter((s) => s.key != set.key),
                            )
                        }
                    />
                ))}
                <Button
                    startIcon={<AddIcon />}
                    disabled={full}
                    onClick={() =>
                        updateSets((sets) => [
                            ...sets,
                            NewActivityUtils.emptySet(),
                        ])
                    }
                >
                    {translate("add_set")}
                </Button>
            </div>
            <hr />
            <Button
                variant="contained"
                className="full-width-button"
                disabled={!NewActivityUtils.isValid(form, new Date())}
                onClick={save}
            >
                {translate("save")}
            </Button>
        </>
    );
}
