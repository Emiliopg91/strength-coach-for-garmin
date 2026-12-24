import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { StepType } from "@/utils/backend/models";
import { useWarmupLoads } from "@/hooks/useWarmupLoads";
import {
    LeafStep,
    RampUpSet,
    UpdateSteps,
    WorkoutUtils,
} from "@/utils/WorkoutUtils";
import { StepScroll } from "@/utils/StepScroll";
import { TimeUtils } from "@/utils/TimeUtils";
import { SelectChangeEvent } from "@mui/material";
import { memo, useContext, useState } from "react";
import { ExerciseOption } from "@/context/AppContext";
import { ExerciseField } from "@/components/Fields/ExerciseField";
import { LimitType, LoadType, RestType } from "./leaf/types";
import { StepTypeSelect } from "./leaf/StepTypeSelect";
import { LimitControls } from "./leaf/LimitControls";
import { RestControls } from "./leaf/RestControls";
import { StepNotesField } from "./leaf/StepNotesField";
import { StepActions } from "./leaf/StepActions";
import { WarmupTypeSelect } from "./leaf/WarmupTypeSelect";
import { RampUpSets } from "./leaf/RampUpSets";

type Props = {
    leaf: LeafStep;
    index: number;
    sameLevel: number;
    exercisesCatalog: ExerciseOption[];
    // Must be stable, or every step would re-render on each keystroke
    updateSiblings: UpdateSteps;
};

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
    const formattedTime = leaf.time != null ? TimeUtils.format(leaf.time) : "";
    const formattedRest =
        typeof leaf.rest === "number" ? TimeUtils.format(leaf.rest) : "";
    const selected =
        exercisesCatalog.find(
            (e) => e.exCat == leaf.exCat && e.exId == leaf.exId,
        ) ?? undefined;
    // Those of the warm-ups depend on the equipment, so the backend tells them
    const sets = leaf.rampUp ?? [leaf];
    const warmupLoads = useWarmupLoads(
        leaf.exCat,
        leaf.exId,
        selected?.zone ?? null,
        leaf.kind == StepType.Warmup ? sets.map((s) => s.oneRmPct ?? 0) : [],
    );
    // Live preview of the load a percentage resolves to; until it is known (the 1RMs still loading,
    // with oneRm undefined), the load it resolved to when last saved
    const percentPreview = (
        set: RampUpSet,
        warmupLoad: number | null | undefined,
    ): string | null => {
        if (
            set.oneRmPct == null ||
            WorkoutUtils.rampUpSetErrors(set).oneRmPct
        ) {
            return null;
        }
        if (selected?.oneRm === null) {
            return translate("no_recent_one_rm");
        }
        const load =
            leaf.kind == StepType.Warmup
                ? warmupLoad
                : selected?.oneRm !== undefined
                  ? WorkoutUtils.percentLoad(
                        selected.oneRm,
                        set.oneRmPct,
                        selected.increment ?? 0,
                    )
                  : undefined;
        const weight = load != null ? fromKg(load) : set.weight;
        return weight != null
            ? "≈ " + formatNumber(weight, 1) + " " + getWeightUnit()
            : null;
    };
    const percentPreviews = sets.map((set, idx) =>
        percentPreview(set, warmupLoads[idx]),
    );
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

    const onPercentChange = (oneRmPct: number) => {
        onChange({ ...leaf, oneRmPct });
    };

    // Either way it starts with the defaults, for the exercise already picked
    const onWarmupTypeChange = (rampUp: boolean) => {
        setRestInput(null);
        onChange({
            ...structuredClone(
                rampUp
                    ? WorkoutUtils.DEFAULT_RAMP_UP
                    : WorkoutUtils.DEFAULT_WARMUP,
            ),
            exCat: leaf.exCat,
            exId: leaf.exId,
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
        const time = TimeUtils.parse(value);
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
        const rest = TimeUtils.parse(value);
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
            ...(leaf.rampUp && {
                rampUp: leaf.rampUp.map((set) => ({
                    ...set,
                    weight: set.oneRmPct != null ? null : set.weight,
                    notes:
                        selected?.autoNotes || opt?.autoNotes ? "" : set.notes,
                })),
            }),
        });
    };

    const restControls = (
        <RestControls
            restType={restType}
            error={errors.rest}
            timeValue={restInput ?? formattedRest}
            onRestTypeChange={onRestTypeChange}
            onRestTimeChange={onRestTimeChange}
            onRestTimeBlur={() => setRestInput(null)}
        />
    );

    return (
        <div
            ref={(element) => StepScroll.register(leaf, element)}
            className="step-leaf"
        >
            <div className="step-leaf-header">
                <StepTypeSelect value={leaf.kind} onChange={onTypeChange} />
                {leaf.kind == StepType.Warmup && (
                    <WarmupTypeSelect
                        rampUp={leaf.rampUp != null}
                        onChange={onWarmupTypeChange}
                    />
                )}
                {isActive && (
                    <ExerciseField
                        selected={selected}
                        singleLine
                        error={
                            errors.exercise ||
                            (leaf.rampUp != null && leaf.exCat == null)
                        }
                        onChange={(opt) => onExerciseChange(opt!)}
                        onClear={
                            leaf.kind != StepType.Exercise && !leaf.rampUp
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
                        className="step-exercise"
                    />
                )}
                <StepActions
                    index={index}
                    sameLevel={sameLevel}
                    onMove={onMove}
                    onDelete={onDelete}
                />
            </div>

            {leaf.rampUp ? (
                <RampUpSets
                    sets={leaf.rampUp}
                    previews={percentPreviews}
                    notesPlaceholder={notesPlaceholder}
                    generatedNotes={!!selected?.autoNotes}
                    rest={restControls}
                    onChange={(rampUp) => onChange({ ...leaf, rampUp })}
                />
            ) : (
                <div className="step-leaf-fields">
                    <LimitControls
                        leaf={leaf}
                        isActive={isActive}
                        errors={errors}
                        limit={limit}
                        loadType={loadType}
                        timeValue={timeInput ?? formattedTime}
                        percentPreview={percentPreviews[0]}
                        onLimitChange={onLimitChange}
                        onRepsChange={onRepsChange}
                        onTimeChange={onTimeChange}
                        onTimeBlur={() => setTimeInput(null)}
                        onLoadTypeChange={onLoadTypeChange}
                        onWeightChange={onWeightChange}
                        onPercentChange={onPercentChange}
                    />
                    {/* The rest selector always stays on the line of the notes */}
                    <div className="step-leaf-rest">
                        {isActive && restControls}
                        <StepNotesField
                            value={leaf.notes ?? ""}
                            placeholder={notesPlaceholder}
                            generated={isActive && !!selected?.autoNotes}
                            onChange={(notes) => onChange({ ...leaf, notes })}
                        />
                    </div>
                </div>
            )}
        </div>
    );
}

// Typing in a step, or in the fields of the workout, must not re-render the rest of them
export const WorkoutSetLeaf = memo(SetLeaf);
