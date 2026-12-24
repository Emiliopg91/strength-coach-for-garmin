import { RepetitionsField } from "@/components/Fields/RepetitionsField";
import { WeightField } from "@/components/Fields/WeightField";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { RampUpSet, WorkoutUtils } from "@/utils/WorkoutUtils";
import AddCircleOutlineRoundedIcon from "@mui/icons-material/AddCircleOutlineRounded";
import ClearIcon from "@mui/icons-material/Clear";
import {
    FormControl,
    IconButton,
    InputLabel,
    MenuItem,
    Select,
    Tooltip,
} from "@mui/material";
import { useContext, useId } from "react";
import { PercentField } from "./PercentField";
import { StepNotesField } from "./StepNotesField";
import { LoadType } from "./types";

type Props = {
    sets: RampUpSet[];
    /** Load each percentage resolves to, null for those by weight */
    previews: (string | null)[];
    notesPlaceholder: string | undefined;
    generatedNotes: boolean;
    /** Rest between the sets */
    rest: React.ReactNode;
    onChange: (sets: RampUpSet[]) => void;
};

/** Ramp-up sets of a warm-up, a row each, under what they share: how they are loaded and the rest. */
export function RampUpSets({
    sets,
    previews,
    notesPlaceholder,
    generatedNotes,
    rest,
    onChange,
}: Props) {
    const { translate, getWeightUnit } = useContext(I18nSettingsContext);
    const loadLabelId = useId();
    const byPercentage = sets[0].oneRmPct != null;

    const update = (idx: number, changes: Partial<RampUpSet>) =>
        onChange(
            sets.map((set, i) => (i == idx ? { ...set, ...changes } : set)),
        );

    return (
        <div className="ramp-up">
            <div className="step-leaf-fields">
                <FormControl size="small" className="step-load-type">
                    <InputLabel id={loadLabelId}>
                        {translate("load_type")}
                    </InputLabel>
                    <Select
                        labelId={loadLabelId}
                        value={
                            byPercentage
                                ? LoadType.OneRmPercent
                                : LoadType.Weight
                        }
                        label={translate("load_type")}
                        onChange={(e) =>
                            onChange(
                                WorkoutUtils.rampUpLoadedBy(
                                    sets,
                                    e.target.value == LoadType.OneRmPercent,
                                ),
                            )
                        }
                    >
                        <MenuItem value={LoadType.OneRmPercent}>
                            {"% " + translate("rm")}
                        </MenuItem>
                        <MenuItem value={LoadType.Weight}>
                            {getWeightUnit()}
                        </MenuItem>
                    </Select>
                </FormControl>
                {rest}
                <Tooltip title={translate("add_ramp_up_set")}>
                    <IconButton
                        size="small"
                        className="ramp-up-add"
                        onClick={() =>
                            onChange([
                                ...sets,
                                WorkoutUtils.nextRampUpSet(sets),
                            ])
                        }
                    >
                        <AddCircleOutlineRoundedIcon fontSize="small" />
                    </IconButton>
                </Tooltip>
            </div>
            {sets.map((set, idx) => {
                const errors = WorkoutUtils.rampUpSetErrors(set);
                return (
                    <div key={idx} className="step-leaf-fields ramp-up-set">
                        <span className="ramp-up-number">{idx + 1}</span>
                        <RepetitionsField
                            label="repetitions"
                            value={set.reps}
                            min={1}
                            error={errors.reps}
                            onChange={(reps) => update(idx, { reps })}
                            className="step-reps"
                        />
                        {byPercentage ? (
                            <PercentField
                                value={set.oneRmPct}
                                error={errors.oneRmPct}
                                warmup
                                preview={previews[idx]}
                                onChange={(oneRmPct) =>
                                    update(idx, { oneRmPct, weight: null })
                                }
                            />
                        ) : (
                            <WeightField
                                allowEmpty
                                error={errors.weight}
                                value={set.weight}
                                onChange={(weight) =>
                                    update(idx, {
                                        weight:
                                            weight == null
                                                ? null
                                                : Math.round(weight * 10) / 10,
                                    })
                                }
                                className="step-weight"
                            />
                        )}
                        <StepNotesField
                            value={set.notes ?? ""}
                            placeholder={notesPlaceholder}
                            generated={generatedNotes}
                            onChange={(notes) => update(idx, { notes })}
                        />
                        <Tooltip title={translate("delete")}>
                            <span>
                                <IconButton
                                    size="small"
                                    color="error"
                                    disabled={sets.length <= 1}
                                    onClick={() =>
                                        onChange(
                                            sets.filter((_, i) => i != idx),
                                        )
                                    }
                                >
                                    <ClearIcon fontSize="small" />
                                </IconButton>
                            </span>
                        </Tooltip>
                    </div>
                );
            })}
        </div>
    );
}
