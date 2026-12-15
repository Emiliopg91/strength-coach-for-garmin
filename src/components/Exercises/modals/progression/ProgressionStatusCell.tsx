import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import {
    centeredLabelSx,
    referenceInputStyle,
    referenceOutlineSx,
} from "@/components/Fields/centeredFieldStyles";
import { ReferenceInput } from "@/components/Fields/ReferenceInput";
import { Button, TextField } from "@mui/material";
import React, { useContext, useState } from "react";
import { Progression } from "./useProgression";

type Props = {
    progression: Progression;
    unilateral: boolean;
};

/** Weight typed in `text`, up to two decimals, `null` if it isn't a valid one. */
function parseWeight(text: string): number | null {
    const weight = parseFloat(text);
    return /^\d*([.,]\d{0,2})?$/.test(text) && !isNaN(weight) && weight >= 0
        ? weight
        : null;
}

/**
 * Current progression of the exercise, as a single field of reps and weight split by a fixed "x",
 * as the "/reference" of the set fields: once changed, saving updates the workouts that program the
 * exercise.
 */
export function ProgressionStatusCell({ progression, unilateral }: Props) {
    const { fromKg } = useContext(I18nSettingsContext);
    const { progressionStatus } = progression;

    if (!progressionStatus) {
        return null;
    }

    // Reps of each side for a unilateral exercise, as they are trained
    const reps = unilateral
        ? progressionStatus.reps / 2
        : progressionStatus.reps;
    // Two decimals at most, as the field takes, whatever the unit
    const weight = Math.round(fromKg(progressionStatus.weight) * 100) / 100;

    return (
        <StatusField
            // Remounted with what was saved, or when the reps change of meaning
            key={`${reps}|${weight}|${unilateral}`}
            progression={progression}
            currentReps={reps}
            currentWeight={weight}
        />
    );
}

type FieldProps = {
    progression: Progression;
    currentReps: number;
    currentWeight: number;
};

function StatusField({ progression, currentReps, currentWeight }: FieldProps) {
    const { translate, getWeightUnit } = useContext(I18nSettingsContext);
    const [reps, setReps] = useState<number | null>(currentReps);
    const [weight, setWeight] = useState<number | null>(currentWeight);
    // Raw reps while editing, so an empty field can be typed over
    const [repsInput, setRepsInput] = useState<string | null>(null);

    const valid = reps != null && reps > 0 && weight != null;
    const changed = reps != currentReps || weight != currentWeight;

    const save = () => {
        if (valid && changed) {
            progression.setStatus(weight, reps);
        }
    };

    // Invalid reps are reverted on the spot, resetting the DOM value by hand as in the set fields
    const onRepsChange = (e: React.ChangeEvent<HTMLInputElement>) => {
        if (!e.target.validity.badInput && e.target.value == "") {
            setRepsInput("");
            setReps(null);
            return;
        }
        const typed = Number(e.target.value);
        if (
            e.target.validity.badInput ||
            !Number.isInteger(typed) ||
            typed < 0
        ) {
            setRepsInput(null);
            e.target.value = reps?.toString() ?? "";
            return;
        }
        setRepsInput(e.target.value);
        setReps(typed);
    };

    const displayed = repsInput ?? reps?.toString() ?? "";

    return (
        <>
            <TextField
                error={!valid}
                type="number"
                size="small"
                sx={{ width: 100 }}
                value={displayed}
                onChange={onRepsChange}
                onBlur={() => setRepsInput(null)}
                onKeyDown={(e) => {
                    if (e.key == "Enter") {
                        save();
                    }
                }}
                slotProps={{
                    htmlInput: {
                        className: "no-spinner",
                        inputMode: "numeric",
                        min: 1,
                        max: 999,
                        step: 1,
                        style: referenceInputStyle(displayed),
                    },
                    input: {
                        sx: referenceOutlineSx,
                        endAdornment: (
                            <ReferenceInput
                                value={weight}
                                format={String}
                                parse={parseWeight}
                                inputMode="decimal"
                                step={0.01}
                                separator="x"
                                suffix={getWeightUnit()}
                                onChange={setWeight}
                            />
                        ),
                    },
                    inputLabel: {
                        sx: centeredLabelSx,
                        shrink: true,
                    },
                }}
            />
            <Button
                onClick={save}
                disabled={!valid || !changed}
                variant="contained"
                sx={{ ml: 1, mt: 0.25 }}
                title={translate("edit_progression_hint")}
            >
                {translate("save")}
            </Button>
        </>
    );
}
