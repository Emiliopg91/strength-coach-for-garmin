import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { StepType } from "@/utils/backend/models";
import { LeafStep, UpdateSteps, WorkoutUtils } from "@/utils/WorkoutUtils";
import { StepScroll } from "@/utils/StepScroll";
import { Box, SelectChangeEvent } from "@mui/material";
import { memo, useContext, useState } from "react";
import { ExerciseOption } from "@/context/AppContext";
import { ExerciseField } from "@/components/Fields/ExerciseField";
import { LimitType, LoadType, RestType } from "./leaf/types";
import { StepTypeSelect } from "./leaf/StepTypeSelect";
import { LimitControls } from "./leaf/LimitControls";
import { RestControls } from "./leaf/RestControls";
import { StepNotesField } from "./leaf/StepNotesField";
import { StepActions } from "./leaf/StepActions";

type Props = {
    leaf: LeafStep;
    index: number;
    sameLevel: number;
    exercisesCatalog: ExerciseOption[];
    // Must be stable, or every step would re-render on each keystroke
    updateSiblings: UpdateSteps;
};

/// Seconds as "MM:SS"
function formatTime(seconds: number): string {
    return `${String(Math.floor(seconds / 60)).padStart(2, "0")}:${String(seconds % 60).padStart(2, "0")}`;
}

/**
 * Seconds typed as "MM:SS", "M:S" or bare minutes, or null for keystrokes that break the pattern
 * (including seconds over 59), which are dropped.
 */
function parseTime(value: string): number | null {
    if (!/^\d{0,3}(:([0-5]\d?)?)?$/.test(value)) {
        return null;
    }
    const [minutes, seconds = 0] = value
        .split(":")
        .map((p) => parseInt(p) || 0);
    return minutes * 60 + seconds;
}

function SetLeaf({
    leaf,
    index,
    sameLevel,
    exercisesCatalog,
    updateSiblings,
}: Props) {
    const { translate, formatNumber, getWeightUnit, fromKg } =
        useContext(I18nSettingsContext);
    const loadType =
        leaf.oneRmPct != null
            ? LoadType.OneRmPercent
            : leaf.weight == null
              ? LoadType.Bodyweight
              : LoadType.Weight;
    const [timeInput, setTimeInput] = useState<string | null>(null);
    const [restInput, setRestInput] = useState<string | null>(null);
    const restType =
        leaf.rest == null
            ? RestType.None
            : leaf.rest === "lap"
              ? RestType.Lap
              : RestType.Time;
    const isActive = leaf.kind != StepType.Rest;
    const errors = WorkoutUtils.leafErrors(leaf);
    const limit = isActive
        ? leaf.reps != null
            ? LimitType.Reps
            : leaf.time != null
              ? LimitType.Time
              : LimitType.Lap
        : leaf.time != null
          ? LimitType.Time
          : LimitType.Lap;
    const formattedTime = leaf.time != null ? formatTime(leaf.time) : "";
    const formattedRest =
        typeof leaf.rest === "number" ? formatTime(leaf.rest) : "";
    const selected =
        exercisesCatalog.find(
            (e) => e.exCat == leaf.exCat && e.exId == leaf.exId,
        ) ?? undefined;
    // Live preview of the load a percentage resolves to; until the 1RMs load (oneRm undefined),
    // the load it resolved to when last saved
    const percentPreview: string | null = (() => {
        if (leaf.oneRmPct == null || errors.oneRmPct) {
            return null;
        }
        if (selected?.oneRm === undefined) {
            return leaf.weight != null
                ? "≈ " + formatNumber(leaf.weight, 1) + " " + getWeightUnit()
                : null;
        }
        if (selected.oneRm === null) {
            return translate("no_recent_one_rm");
        }
        const kg = WorkoutUtils.percentLoad(
            selected.oneRm,
            leaf.oneRmPct,
            selected.increment ?? 0,
        );
        return "≈ " + formatNumber(fromKg(kg), 1) + " " + getWeightUnit();
    })();
    const notesPlaceholder =
        leaf.kind == StepType.Exercise
            ? (selected?.notes ?? undefined)
            : undefined;

    const onChange = (next: LeafStep) => {
        updateSiblings((steps) => WorkoutUtils.replaceStep(steps, index, next));
    };

    const onMove = (to: number) => {
        updateSiblings((steps) => WorkoutUtils.swapSteps(steps, index, to));
        StepScroll.revealAfterMove(leaf);
    };

    const onDelete = () => {
        updateSiblings((steps) => WorkoutUtils.removeStep(steps, index));
    };

    const onTypeChange = (e: SelectChangeEvent<string>) => {
        const kind = e.target.value as StepType;
        const next = WorkoutUtils.getDefaultLeaf(kind);
        // Rests have no exercise nor rest of their own; any other kind keeps the ones already
        // picked, and a former rest step starts with the default rest
        onChange(
            kind == StepType.Rest
                ? next
                : {
                      ...next,
                      exCat: leaf.exCat,
                      exId: leaf.exId,
                      rest:
                          leaf.kind == StepType.Rest
                              ? next.rest
                              : (leaf.rest ?? null),
                  },
        );
    };

    const onLimitChange = (e: SelectChangeEvent<number>) => {
        const obj = { ...leaf };
        switch (e.target.value as LimitType) {
            case LimitType.Lap:
                obj.reps = null;
                obj.time = null;
                break;
            case LimitType.Reps:
                obj.reps = 1;
                obj.time = null;
                break;
            case LimitType.Time:
                obj.time = 60;
                obj.reps = null;
                break;
        }
        onChange(obj);
    };

    // A cleared field stays a weight of 0: no weight at all is the bodyweight load
    const onWeightChange = (weight: number | null) => {
        onChange({
            ...leaf,
            weight: weight == null ? 0 : Math.round(weight * 10) / 10,
        });
    };

    const onLoadTypeChange = (e: SelectChangeEvent<number>) => {
        switch (e.target.value as LoadType) {
            case LoadType.Bodyweight:
                onChange({ ...leaf, weight: null, oneRmPct: null });
                break;
            case LoadType.Weight:
                onChange({ ...leaf, weight: 0, oneRmPct: null });
                break;
            case LoadType.OneRmPercent:
                onChange({ ...leaf, weight: null, oneRmPct: 70 });
                break;
        }
    };

    // Integers only; clearing the field leaves it invalid until a value is typed
    const onPercentChange = (e: React.ChangeEvent<HTMLInputElement>) => {
        const value = e.target.value;
        if (!/^\d{0,3}$/.test(value)) {
            return;
        }
        onChange({
            ...leaf,
            oneRmPct: value == "" ? 0 : parseInt(value),
        });
    };

    const onRepsChange = (reps: number | null) => {
        onChange({
            ...leaf,
            reps,
        });
    };

    const onTimeChange = (e: React.ChangeEvent<HTMLInputElement>) => {
        const value = e.target.value;
        const time = parseTime(value);
        if (time == null) {
            return;
        }
        setTimeInput(value);
        onChange({ ...leaf, time });
    };

    const onRestTypeChange = (e: SelectChangeEvent<number>) => {
        setRestInput(null);
        switch (e.target.value as RestType) {
            case RestType.None:
                onChange({ ...leaf, rest: null });
                break;
            case RestType.Lap:
                onChange({ ...leaf, rest: "lap" });
                break;
            case RestType.Time:
                onChange({ ...leaf, rest: WorkoutUtils.DEFAULT_REST_TIME });
                break;
        }
    };

    const onRestTimeChange = (e: React.ChangeEvent<HTMLInputElement>) => {
        const value = e.target.value;
        const rest = parseTime(value);
        if (rest == null) {
            return;
        }
        setRestInput(value);
        onChange({ ...leaf, rest });
    };

    const onExerciseChange = (opt: ExerciseOption) => {
        onChange({
            ...leaf,
            exCat: opt?.exCat ?? null,
            exId: opt?.exId ?? null,
            // A percentage resolved for the previous exercise no longer applies
            weight: leaf.oneRmPct != null ? null : leaf.weight,
            // Nor do the notes generated for it, or the typed ones if they are to be generated
            notes: selected?.autoNotes || opt?.autoNotes ? "" : leaf.notes,
        });
    };

    return (
        <Box
            ref={(element: HTMLElement | null) =>
                StepScroll.register(leaf, element)
            }
            sx={{
                display: "flex",
                flexDirection: "column",
                gap: 1,
                px: 1,
                py: 1.5,
            }}
        >
            <Box
                sx={{
                    display: "flex",
                    flexWrap: "wrap",
                    // A multiline exercise grows downwards without dragging the rest of the row
                    alignItems: "flex-start",
                    gap: 1,
                }}
            >
                <StepTypeSelect value={leaf.kind} onChange={onTypeChange} />
                {isActive && (
                    <ExerciseField
                        selected={selected}
                        singleLine
                        error={errors.exercise}
                        onChange={(opt) => onExerciseChange(opt!)}
                        onClear={
                            leaf.kind != StepType.Exercise
                                ? () =>
                                      onChange({
                                          ...leaf,
                                          exCat: null,
                                          exId: null,
                                          notes: selected?.autoNotes
                                              ? ""
                                              : leaf.notes,
                                          // Without an exercise there is no 1RM
                                          ...(leaf.oneRmPct != null && {
                                              weight: 0,
                                              oneRmPct: null,
                                          }),
                                      })
                                : undefined
                        }
                        sx={{ flex: 1, minWidth: 250 }}
                    />
                )}
                <StepActions
                    index={index}
                    sameLevel={sameLevel}
                    onMove={onMove}
                    onDelete={onDelete}
                />
            </Box>

            <Box
                sx={{
                    display: "flex",
                    flexWrap: "wrap",
                    alignItems: "center",
                    gap: 1,
                }}
            >
                <LimitControls
                    leaf={leaf}
                    isActive={isActive}
                    errors={errors}
                    limit={limit}
                    loadType={loadType}
                    timeValue={timeInput ?? formattedTime}
                    percentPreview={percentPreview}
                    onLimitChange={onLimitChange}
                    onRepsChange={onRepsChange}
                    onTimeChange={onTimeChange}
                    onTimeBlur={() => setTimeInput(null)}
                    onLoadTypeChange={onLoadTypeChange}
                    onWeightChange={onWeightChange}
                    onPercentChange={onPercentChange}
                />
                {/* The rest selector always stays on the line of the notes */}
                <Box
                    sx={{
                        display: "flex",
                        alignItems: "center",
                        gap: 1,
                        flex: 1,
                    }}
                >
                    {isActive && (
                        <RestControls
                            restType={restType}
                            error={errors.rest}
                            timeValue={restInput ?? formattedRest}
                            onRestTypeChange={onRestTypeChange}
                            onRestTimeChange={onRestTimeChange}
                            onRestTimeBlur={() => setRestInput(null)}
                        />
                    )}
                    <StepNotesField
                        value={leaf.notes ?? ""}
                        placeholder={notesPlaceholder}
                        generated={isActive && !!selected?.autoNotes}
                        onChange={(notes) => onChange({ ...leaf, notes })}
                    />
                </Box>
            </Box>
        </Box>
    );
}

// Typing in a step, or in the fields of the workout, must not re-render the rest of them
export const WorkoutSetLeaf = memo(SetLeaf);
