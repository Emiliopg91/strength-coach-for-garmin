import { WeightField } from "@/components/Fields/WeightField";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { Button, TextField } from "@mui/material";
import { useContext } from "react";
import { Progression } from "./useProgression";
import "@/styles/Exercises/ExerciseModal.css";

type Props = {
    progression: Progression;
};

/** Table row editing the reps range and weight increment of the progression. */
export function ProgressionParametersRow({ progression }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const {
        rangeInput,
        weightInput,
        setWeightInput,
        parsedRange,
        parametersChanged,
        onRangeChange,
        updateProgressionParameters,
    } = progression;

    return (
        <tr>
            <td>{translate("progression")}:</td>
            <td>
                <TextField
                    size="small"
                    error={parsedRange == null}
                    value={rangeInput}
                    placeholder="8-10-12"
                    className="progression-range"
                    slotProps={{
                        htmlInput: {
                            inputMode: "numeric",
                        },
                    }}
                    onChange={onRangeChange}
                    label={translate("reps_range")}
                />
                <WeightField
                    value={weightInput}
                    onChange={(weight) => {
                        setWeightInput(weight!);
                    }}
                    className="progression-weight"
                    allowEmpty={false}
                />
                <Button
                    onClick={updateProgressionParameters}
                    disabled={!parametersChanged}
                    variant="contained"
                    className="field-side-button"
                >
                    {translate("apply")}
                </Button>
            </td>
        </tr>
    );
}
