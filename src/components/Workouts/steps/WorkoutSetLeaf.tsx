import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { StepType } from "@/utils/backend/models";
import { useWarmupLoads } from "@/hooks/useWarmupLoads";
import { LeafStep, UpdateSteps, WorkoutUtils } from "@/utils/WorkoutUtils";
import { StepScroll } from "@/utils/StepScroll";
import { TimeUtils } from "@/utils/TimeUtils";
import { SelectChangeEvent } from "@mui/material";
import { memo, useContext, useState } from "react";
import { ExerciseOption } from "@/context/AppContext";
import { ExerciseField } from "@/components/Fields/ExerciseField";
import { RestType } from "./leaf/types";
import { StepTypeSelect } from "./leaf/StepTypeSelect";
import { RestControls } from "./leaf/RestControls";
import { StepActions } from "./leaf/StepActions";
import { SetControls } from "./leaf/SetControls";
import { WarmupSets } from "./leaf/WarmupSets";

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
    const [restInput, setRestInput] = useState<string | null>(null);
    const restType =
        leaf.rest == null
            ? RestType.None
            : leaf.rest === "lap"
              ? RestType.Lap
              : RestType.Time;
    const isActive = leaf.kind != StepType.Rest;
    const errors = WorkoutUtils.leafErrors(leaf);
    const formattedRest =
        typeof leaf.rest === "number" ? TimeUtils.format(leaf.rest) : "";
    const selected =
        exercisesCatalog.find(
            (e) => e.exCat == leaf.exCat && e.exId == leaf.exId,
        ) ?? undefined;
    // Those of the warm-ups depend on the equipment, so the backend tells them
    const sets = WorkoutUtils.leafSets(leaf);
    const warmupLoads = useWarmupLoads(
        leaf.exCat,
        leaf.exId,
        selected?.zone ?? null,
        leaf.kind == StepType.Warmup ? sets.map((s) => s.oneRmPct ?? 0) : [],
    );
    // Live preview of the load a percentage resolves to; until it is known (the 1RMs still loading,
    // with oneRm undefined), the load it resolved to when last saved
    const percentPreview = (
        set: LeafStep,
        warmupLoad: number | null | undefined,
    ): string | null => {
        if (set.oneRmPct == null || WorkoutUtils.leafErrors(set).oneRmPct) {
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

    // The exercise is of all the sets, and what depends on it is updated in each
    const onExerciseChange = (opt: ExerciseOption | undefined) => {
        const generated = selected?.autoNotes || opt?.autoNotes;
        const next = {
            ...leaf,
            exCat: opt?.exCat ?? null,
            exId: opt?.exId ?? null,
        };
        onChange(
            WorkoutUtils.withSets(
                next,
                WorkoutUtils.leafSets(next).map((set) => ({
                    ...set,
                    // A percentage resolved for the previous exercise no longer applies, and
                    // without an exercise there is no 1RM
                    ...(set.oneRmPct != null && {
                        weight: opt ? null : 0,
                        oneRmPct: opt ? set.oneRmPct : null,
                    }),
                    // Nor do the notes generated for it, or the typed ones if they are to be generated
                    notes: generated ? "" : set.notes,
                })),
            ),
        );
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
                {isActive && (
                    <ExerciseField
                        selected={selected}
                        singleLine
                        error={errors.exercise}
                        onChange={(opt) => onExerciseChange(opt!)}
                        onClear={
                            leaf.kind != StepType.Exercise
                                ? () => onExerciseChange(undefined)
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

            {leaf.kind == StepType.Warmup ? (
                <WarmupSets
                    sets={sets}
                    previews={percentPreviews}
                    notesPlaceholder={notesPlaceholder}
                    generatedNotes={!!selected?.autoNotes}
                    rest={restControls}
                    onChange={(next) =>
                        onChange(WorkoutUtils.withSets(leaf, next))
                    }
                />
            ) : (
                <div className="step-leaf-fields">
                    <SetControls
                        set={leaf}
                        percentPreview={percentPreviews[0]}
                        notesPlaceholder={notesPlaceholder}
                        generatedNotes={isActive && !!selected?.autoNotes}
                        rest={isActive && restControls}
                        onChange={onChange}
                    />
                </div>
            )}
        </div>
    );
}

// Typing in a step, or in the fields of the workout, must not re-render the rest of them
export const WorkoutSetLeaf = memo(SetLeaf);
