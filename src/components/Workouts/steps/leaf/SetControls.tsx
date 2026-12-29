import { StepType } from "@/utils/backend/models";
import { TimeUtils } from "@/utils/TimeUtils";
import { LeafStep, WorkoutUtils } from "@/utils/WorkoutUtils";
import { SelectChangeEvent } from "@mui/material";
import { useState } from "react";
import { LimitControls } from "./LimitControls";
import { StepNotesField } from "./StepNotesField";
import { LimitType, LoadType } from "./types";

type Props = {
    /** The step, or one of the sets of a warm-up */
    set: LeafStep;
    /** Load the percentage resolves to, shown next to it */
    percentPreview: string | null;
    notesPlaceholder: string | undefined;
    generatedNotes: boolean;
    /** Controls of the rest, when it is of this set alone */
    rest?: React.ReactNode;
    onChange: (set: LeafStep) => void;
};

/** What a set has of its own: its limit, load and notes. */
export function SetControls({
    set,
    percentPreview,
    notesPlaceholder,
    generatedNotes,
    rest,
    onChange,
}: Props) {
    const [timeInput, setTimeInput] = useState<string | null>(null);
    const isActive = set.kind != StepType.Rest;
    const loadType =
        set.oneRmPct != null
            ? LoadType.OneRmPercent
            : set.weight == null
              ? LoadType.Bodyweight
              : LoadType.Weight;
    const limit =
        isActive && set.reps != null
            ? LimitType.Reps
            : set.time != null
              ? LimitType.Time
              : LimitType.Lap;
    const formattedTime = set.time != null ? TimeUtils.format(set.time) : "";

    const onLimitChange = (e: SelectChangeEvent<number>) => {
        switch (e.target.value as LimitType) {
            case LimitType.Lap:
                onChange({ ...set, reps: null, time: null });
                break;
            case LimitType.Reps:
                onChange({ ...set, reps: 1, time: null });
                break;
            case LimitType.Time:
                onChange({ ...set, reps: null, time: 60 });
                break;
        }
    };

    const onTimeChange = (e: React.ChangeEvent<HTMLInputElement>) => {
        const value = e.target.value;
        const time = TimeUtils.parse(value);
        if (time == null) {
            return;
        }
        setTimeInput(value);
        onChange({ ...set, time });
    };

    const onLoadTypeChange = (e: SelectChangeEvent<number>) => {
        switch (e.target.value as LoadType) {
            case LoadType.Bodyweight:
                onChange({ ...set, weight: null, oneRmPct: null });
                break;
            case LoadType.Weight:
                onChange({ ...set, weight: 0, oneRmPct: null });
                break;
            case LoadType.OneRmPercent:
                onChange({ ...set, weight: null, oneRmPct: 70 });
                break;
        }
    };

    // A cleared field stays a weight of 0: no weight at all is the bodyweight load
    const onWeightChange = (weight: number | null) => {
        onChange({
            ...set,
            weight: weight == null ? 0 : Math.round(weight * 10) / 10,
        });
    };

    return (
        <>
            <LimitControls
                leaf={set}
                isActive={isActive}
                errors={WorkoutUtils.leafErrors(set)}
                limit={limit}
                loadType={loadType}
                timeValue={timeInput ?? formattedTime}
                percentPreview={percentPreview}
                onLimitChange={onLimitChange}
                onRepsChange={(reps) => onChange({ ...set, reps })}
                onTimeChange={onTimeChange}
                onTimeBlur={() => setTimeInput(null)}
                onLoadTypeChange={onLoadTypeChange}
                onWeightChange={onWeightChange}
                onPercentChange={(oneRmPct) => onChange({ ...set, oneRmPct })}
            />
            {/* The rest selector always stays on the line of the notes */}
            <div className="step-leaf-rest">
                {rest}
                <StepNotesField
                    value={set.notes ?? ""}
                    placeholder={notesPlaceholder}
                    generated={generatedNotes}
                    onChange={(notes) => onChange({ ...set, notes })}
                />
            </div>
        </>
    );
}
