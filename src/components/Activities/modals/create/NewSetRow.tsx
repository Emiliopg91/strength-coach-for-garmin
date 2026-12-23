import { useContext, useState } from "react";
import { IconButton, TextField, Tooltip } from "@mui/material";
import ClearIcon from "@mui/icons-material/Clear";
import ContentCopyIcon from "@mui/icons-material/ContentCopy";
import RepeatIcon from "@mui/icons-material/Repeat";
import TimerOutlinedIcon from "@mui/icons-material/TimerOutlined";
import { ExerciseField } from "@/components/Fields/ExerciseField";
import { RepetitionsField } from "@/components/Fields/RepetitionsField";
import { WeightField } from "@/components/Fields/WeightField";
import { StepTypeSelect } from "@/components/Workouts/steps/leaf/StepTypeSelect";
import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { StepType } from "@/utils/backend/models";
import { NewActivityUtils, NewSetForm } from "@/utils/NewActivityUtils";
import { TimeUtils } from "@/utils/TimeUtils";

type Props = {
    /** Null in the rests, which aren't counted. */
    position: number | null;
    set: NewSetForm;
    canDuplicate: boolean;
    onChange: (set: NewSetForm) => void;
    onDuplicate: () => void;
    onDelete: () => void;
};

/** A set or rest of the activity being registered. */
export function NewSetRow({
    position,
    set,
    canDuplicate,
    onChange,
    onDuplicate,
    onDelete,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const { exercisesCatalog, exerciseName } = useContext(AppContext);
    // Raw text while editing, so the formatted time doesn't overwrite partial input
    const [timeInput, setTimeInput] = useState<string | null>(null);
    const errors = NewActivityUtils.setErrors(set);
    const isRest = set.kind == StepType.Rest;
    const selected = exercisesCatalog.find(
        (e) => e.exCat == set.exCat && e.exId == set.exId,
    );

    const onTimeChange = (value: string) => {
        const duration = TimeUtils.parse(value);
        if (duration != null) {
            setTimeInput(value);
            onChange({ ...set, duration });
        }
    };

    // Keeps the values and targets of both ways, to be able to switch back
    const toggleByTime = () => onChange({ ...set, byTime: !set.byTime });

    return (
        <div className="new-activity-set">
            <span className="new-activity-set-position">{position}</span>
            <StepTypeSelect
                value={set.kind}
                onChange={(e) =>
                    onChange({ ...set, kind: e.target.value as StepType })
                }
            />
            <div className="new-activity-set-exercise">
                {/* Not every exercise a watch records is in the catalog */}
                {!isRest && !selected && set.exCat != null && (
                    <>{exerciseName(set.exCat, set.exId)}</>
                )}
                {!isRest && (selected || set.exCat == null) && (
                    <ExerciseField
                        singleLine
                        selected={selected}
                        error={errors.exercise}
                        // Only the exercises need one
                        onClear={
                            set.kind == StepType.Exercise
                                ? undefined
                                : () =>
                                      onChange(
                                          NewActivityUtils.withExercise(
                                              set,
                                              null,
                                              null,
                                          ),
                                      )
                        }
                        onChange={(opt) =>
                            onChange(
                                NewActivityUtils.withExercise(
                                    set,
                                    opt.exCat,
                                    opt.exId,
                                ),
                            )
                        }
                    />
                )}
            </div>
            {isRest || set.byTime ? (
                <TextField
                    label={translate("time") + " (MM:SS)"}
                    size="small"
                    className="new-activity-set-amount"
                    error={errors.duration}
                    value={
                        timeInput ??
                        (set.duration == null
                            ? ""
                            : TimeUtils.format(set.duration))
                    }
                    placeholder="00:00"
                    slotProps={{ htmlInput: { inputMode: "numeric" } }}
                    onChange={(e) => onTimeChange(e.target.value)}
                    onBlur={() => setTimeInput(null)}
                />
            ) : (
                <RepetitionsField
                    label="repetitions"
                    allowEmpty
                    error={errors.reps}
                    value={set.reps}
                    reference={set.repsRef}
                    onChange={(reps) => onChange({ ...set, reps })}
                    className="new-activity-set-amount"
                />
            )}
            {isRest ? (
                <span className="new-activity-set-no-weight" />
            ) : (
                <WeightField
                    allowEmpty
                    value={set.weight}
                    reference={set.weightRef}
                    onChange={(weight) => onChange({ ...set, weight })}
                    className="new-activity-set-amount"
                />
            )}
            <div className="new-activity-set-actions">
                <Tooltip
                    title={translate(
                        set.byTime ? "set_by_reps" : "set_by_time",
                    )}
                >
                    <span>
                        <IconButton
                            size="small"
                            color="inherit"
                            aria-label={translate(
                                set.byTime ? "set_by_reps" : "set_by_time",
                            )}
                            // The rests only have a time
                            disabled={isRest}
                            onClick={toggleByTime}
                        >
                            {set.byTime ? (
                                <RepeatIcon fontSize="small" />
                            ) : (
                                <TimerOutlinedIcon fontSize="small" />
                            )}
                        </IconButton>
                    </span>
                </Tooltip>
                <Tooltip title={translate("duplicate")}>
                    <span>
                        <IconButton
                            size="small"
                            color="inherit"
                            aria-label={translate("duplicate")}
                            disabled={!canDuplicate}
                            onClick={onDuplicate}
                        >
                            <ContentCopyIcon fontSize="small" />
                        </IconButton>
                    </span>
                </Tooltip>
                <Tooltip title={translate("delete")}>
                    <IconButton
                        size="small"
                        color="error"
                        aria-label={translate("delete")}
                        onClick={onDelete}
                    >
                        <ClearIcon fontSize="small" />
                    </IconButton>
                </Tooltip>
            </div>
        </div>
    );
}
