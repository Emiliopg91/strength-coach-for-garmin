import {
    ActivityDraft,
    NewActivity,
    NewActivitySet,
    StepType,
} from "@/utils/backend/models";

/** A set being typed: weights in the display unit, null while a field is empty. */
export type NewSetForm = Omit<NewActivitySet, "reps" | "weight"> & {
    /** Identifies the row, as sets are added and removed. */
    key: number;
    /** Whether it is done by time instead of by reps. */
    byTime: boolean;
    reps: number | null;
    weight: number | null;
};

export type NewActivityForm = {
    name: string;
    workout: number | null;
    start: Date;
    /** Null while empty. */
    minutes: number | null;
    rpe: number | null;
    feeling: number | null;
    notes: string;
    sets: NewSetForm[];
};

export class NewActivityUtils {
    /** Most sets the backend takes in an activity. */
    public static MAX_SETS = 255;

    /** Start offered when the duration isn't known, in minutes before now. */
    private static DEFAULT_MINUTES = 60;

    private static nextKey = 0;

    public static emptySet(): NewSetForm {
        return {
            key: NewActivityUtils.nextKey++,
            kind: StepType.Exercise,
            exCat: null,
            exId: null,
            byTime: false,
            reps: null,
            repsRef: null,
            weight: null,
            weightRef: null,
            duration: null,
            durationRef: null,
        };
    }

    /**
     * The form to register an activity from `draft`, or from scratch without it, as if it had just
     * finished after `seconds`, 0 when unknown.
     */
    public static form(
        draft: ActivityDraft | null,
        seconds: number,
        now: Date,
        fromKg: (kg: number) => number,
    ): NewActivityForm {
        const minutes = seconds > 0 ? Math.max(1, Math.round(seconds / 60)) : 0;
        const start = new Date(
            now.getTime() -
                (minutes || NewActivityUtils.DEFAULT_MINUTES) * 60_000,
        );
        start.setSeconds(0, 0);
        const toDisplay = (kg: number) => Number(fromKg(kg).toFixed(1));

        return {
            name: draft?.name ?? "",
            workout: draft?.workout ?? null,
            start,
            minutes: minutes || null,
            rpe: null,
            feeling: null,
            notes: "",
            sets: draft?.sets.map((set) => ({
                ...set,
                key: NewActivityUtils.nextKey++,
                // Without exercise, like a warm-up, the time is what's usually known
                byTime:
                    set.reps == 0 &&
                    (set.duration != null || set.exCat == null),
                weight: toDisplay(set.weight),
                weightRef:
                    set.weightRef == null ? null : toDisplay(set.weightRef),
            })) ?? [NewActivityUtils.emptySet()],
        };
    }

    /** `sets` with a copy of the one of `key` right after it. */
    public static duplicate(sets: NewSetForm[], key: number): NewSetForm[] {
        return sets.flatMap((set) =>
            set.key == key
                ? [set, { ...set, key: NewActivityUtils.nextKey++ }]
                : [set],
        );
    }

    /** `set` done with another exercise, or none, which the targets weren't meant for. */
    public static withExercise(
        set: NewSetForm,
        exCat: number | null,
        exId: number | null,
    ): NewSetForm {
        if (set.exCat == exCat && set.exId == exId) {
            return set;
        }
        return {
            ...set,
            exCat,
            exId,
            repsRef: null,
            weightRef: null,
            durationRef: null,
        };
    }

    /** Number of each of `sets`, null in the rests, which aren't counted. */
    public static positions(sets: NewSetForm[]): (number | null)[] {
        let position = 0;
        return sets.map((set) =>
            set.kind == StepType.Rest ? null : ++position,
        );
    }

    public static setErrors(set: NewSetForm) {
        // Only the exercises need one: a warm-up can be just some time, or not even that
        if (
            set.kind == StepType.Rest ||
            (set.kind != StepType.Exercise && set.exCat == null)
        ) {
            return { exercise: false, reps: false, duration: false };
        }
        return {
            exercise: set.exCat == null || set.exId == null,
            reps: !set.byTime && !set.reps,
            duration: set.byTime && !set.duration,
        };
    }

    public static isValid(form: NewActivityForm, now: Date): boolean {
        return (
            form.name.trim() != "" &&
            !!form.minutes &&
            // NaN while the date is half typed
            form.start.getTime() <= now.getTime() &&
            form.sets.length > 0 &&
            form.sets.length <= NewActivityUtils.MAX_SETS &&
            form.sets.some(
                (set) => set.kind != StepType.Rest && set.exCat != null,
            ) &&
            form.sets.every(
                (set) =>
                    !Object.values(NewActivityUtils.setErrors(set)).some(
                        Boolean,
                    ),
            )
        );
    }

    /** What the backend stores of `set`: the rests just have their time. */
    private static setToBackend(
        set: NewSetForm,
        toKg: (value: number) => number,
    ): NewActivitySet {
        if (set.kind == StepType.Rest) {
            return {
                exCat: null,
                exId: null,
                kind: set.kind,
                reps: 0,
                repsRef: null,
                weight: 0,
                weightRef: null,
                duration: set.duration || null,
                durationRef: set.durationRef,
            };
        }
        return {
            exCat: set.exCat,
            exId: set.exId,
            kind: set.kind,
            reps: set.byTime ? 0 : (set.reps ?? 0),
            repsRef: set.byTime ? null : set.repsRef,
            weight: toKg(set.weight ?? 0),
            weightRef: set.weightRef == null ? null : toKg(set.weightRef),
            duration: set.byTime ? set.duration || null : null,
            durationRef: set.byTime ? set.durationRef : null,
        };
    }

    /** What the backend stores of a valid `form`. */
    public static toBackend(
        form: NewActivityForm,
        toKg: (value: number) => number,
    ): NewActivity {
        return {
            name: form.name.trim(),
            workout: form.workout,
            timestamp: Math.floor(form.start.getTime() / 1000),
            duration: (form.minutes ?? 0) * 60,
            rpe: form.rpe,
            feeling: form.feeling,
            notes: form.notes.trim() || null,
            sets: form.sets.map((set) =>
                NewActivityUtils.setToBackend(set, toKg),
            ),
        };
    }
}
