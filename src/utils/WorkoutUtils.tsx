import { StepType, WorkoutStep } from "./backend/models";

/// Rest after an active step in the editor: seconds, the lap button or none
export type RestOption = number | "lap" | null;

/// `rest` only lives in the editor; it's stored as a separate rest step right after the leaf
export type LeafStep = Omit<WorkoutStep, "begin_idx" | "idx" | "workout"> & {
    rest?: RestOption;
};

// Groups may wrap other groups (nested repeats)
export interface StepGroup {
    laps: number;
    wrapped: WorkoutStepData[];
}

export type WorkoutStepData = LeafStep | StepGroup;

/// An exercise, by category and id
export interface ExerciseKey {
    ex_cat: number;
    ex_id: number;
}

/// An exercise with the muscles it works, as the catalog brings it
export interface ExerciseMuscles extends ExerciseKey {
    primary_muscles: string[];
    secondary_muscles: string[];
}

/// Applies an edit to the latest steps of a level of the editor, like a state setter
export type UpdateSteps = (
    edit: (steps: WorkoutStepData[]) => WorkoutStepData[],
) => void;

// Per-field flags for a leaf, true when that field would block saving
export interface LeafErrors {
    time: boolean;
    exercise: boolean;
    weight: boolean;
    oneRmPct: boolean;
    reps: boolean;
    rest: boolean;
    notes: string;
}

// Longest time the MM:SS fields can hold
const MAX_TIME = 99 * 60 + 59;
const TIME_PER_REP = 4.5;

export class WorkoutUtils {
    public static isStepGroup(step: WorkoutStepData): step is StepGroup {
        return "wrapped" in step;
    }

    public static replaceStep(
        steps: WorkoutStepData[],
        pos: number,
        step: WorkoutStepData,
    ): WorkoutStepData[] {
        return steps.map((s, idx) => (idx == pos ? step : s));
    }

    public static removeStep(
        steps: WorkoutStepData[],
        pos: number,
    ): WorkoutStepData[] {
        return steps.filter((_, idx) => idx != pos);
    }

    public static swapSteps(
        steps: WorkoutStepData[],
        pos1: number,
        pos2: number,
    ): WorkoutStepData[] {
        const swapped = [...steps];
        swapped[pos1] = steps[pos2];
        swapped[pos2] = steps[pos1];
        return swapped;
    }

    /**
     * Estimated duration in seconds of the editor steps (reps counted at TIME_PER_REP each,
     * lap-button steps/rests add nothing).
     */
    public static calculateTime(steps: WorkoutStepData[]): number {
        let total = 0;

        for (const step of steps) {
            total += WorkoutUtils.isStepGroup(step)
                ? WorkoutUtils.calculateTimeGroup(step)
                : WorkoutUtils.calculateTimeLeaf(step);
        }

        return total;
    }

    private static calculateTimeGroup(group: StepGroup): number {
        return group.laps * WorkoutUtils.calculateTime(group.wrapped);
    }

    private static calculateTimeLeaf(leaf: LeafStep): number {
        let time = 0;

        if (leaf.time) {
            time = leaf.time;
        } else if (leaf.kind != StepType.Rest && leaf.reps) {
            time = leaf.reps * TIME_PER_REP;
        }

        // Rest folded into the step by the editor
        if (typeof leaf.rest === "number") {
            time += leaf.rest;
        }

        return time;
    }

    /**
     * Estimated weight of the editor steps, in the user's unit like their loads (steps without
     * reps or load add nothing).
     */
    public static calculateWeight(steps: WorkoutStepData[]): number {
        let total = 0;

        for (const step of steps) {
            total += WorkoutUtils.isStepGroup(step)
                ? WorkoutUtils.calculateWeightGroup(step)
                : WorkoutUtils.calculateWeightLeaf(step);
        }

        return total;
    }

    private static calculateWeightGroup(group: StepGroup): number {
        return group.laps * WorkoutUtils.calculateWeight(group.wrapped);
    }

    private static calculateWeightLeaf(leaf: LeafStep): number {
        let weight = 0;

        if (leaf.reps && leaf.weight) {
            weight += leaf.reps * leaf.weight;
        }

        return weight;
    }

    /** Exercises of the editor steps, nested ones included, each once in order of appearance. */
    public static stepExercises(steps: WorkoutStepData[]): ExerciseKey[] {
        const exercises = new Map<string, ExerciseKey>();
        const collect = (steps: WorkoutStepData[]) => {
            for (const step of steps) {
                if (WorkoutUtils.isStepGroup(step)) {
                    collect(step.wrapped);
                } else if (step.ex_cat != null && step.ex_id != null) {
                    exercises.set(`${step.ex_cat}-${step.ex_id}`, {
                        ex_cat: step.ex_cat,
                        ex_id: step.ex_id,
                    });
                }
            }
        };
        collect(steps);
        return [...exercises.values()];
    }

    /**
     * Muscles worked by `exercises`, looked up in `catalog`, like the backend's `split_muscles`: a
     * muscle primary for some exercise and secondary for another counts as primary. Also the
     * exercises of the catalog found, in the order of `exercises`.
     */
    public static workedMuscles<T extends ExerciseMuscles>(
        exercises: ExerciseKey[],
        catalog: T[],
    ): { primary: string[]; secondary: string[]; exercises: T[] } {
        const byKey = new Map(
            catalog.map((e) => [`${e.ex_cat}-${e.ex_id}`, e]),
        );
        const found = exercises.flatMap((e) => {
            const entry = byKey.get(`${e.ex_cat}-${e.ex_id}`);
            return entry ? [entry] : [];
        });

        const primary = new Set(found.flatMap((e) => e.primary_muscles));
        const secondary = new Set(found.flatMap((e) => e.secondary_muscles));
        return {
            primary: [...primary],
            secondary: [...secondary].filter((m) => !primary.has(m)),
            exercises: found,
        };
    }

    public static parseWorkoutSteps(
        steps: WorkoutStep[],
        fromKg: (kg: number) => number,
    ): WorkoutStepData[] {
        return WorkoutUtils.parseSortedSteps(
            steps.toSorted((a, b) => a.idx - b.idx),
            fromKg,
        );
    }

    // Walks backwards: a repeat closes its group, which spans from its begin_idx up to itself
    private static parseSortedSteps(
        steps: WorkoutStep[],
        fromKg: (kg: number) => number,
    ): WorkoutStepData[] {
        const elements: WorkoutStepData[] = [];
        let localSteps = steps;

        while (localSteps.length > 0) {
            const elem = localSteps[localSteps.length - 1];

            if (elem.kind == StepType.Repeat) {
                const laps = elem.reps!;
                const wrapped = WorkoutUtils.parseSortedSteps(
                    localSteps.filter(
                        (ws) => ws.idx >= elem.begin_idx! && ws.idx < elem.idx,
                    ),
                    fromKg,
                );
                const element: StepGroup = {
                    laps,
                    wrapped,
                };
                elements.push(element);
                localSteps = localSteps.filter(
                    (ws) => ws.idx < elem.begin_idx!,
                );
            } else {
                elements.push(WorkoutUtils.workoutStepToLeafStep(elem, fromKg));
                localSteps.pop();
            }
        }

        return elements.reverse();
    }

    private static workoutStepToLeafStep(
        step: WorkoutStep,
        fromKg: (kg: number) => number,
    ): LeafStep {
        if (step.kind == StepType.Rest) {
            return {
                kind: StepType.Rest,
                time:
                    step.time !== null && step.time !== undefined
                        ? step.time
                        : null,
                reps:
                    step.reps !== null && step.reps !== undefined
                        ? step.reps
                        : null,
                ex_cat: null,
                ex_id: null,
                weight: null,
                one_rm_pct: null,
                notes: step.notes && step.notes!.length > 0 ? step.notes : "",
                exercise: null,
            };
        } else {
            return {
                kind: step.kind,
                // Reps take precedence over time in the editor, a leftover time would be hidden there
                time:
                    step.reps == null &&
                    step.time !== null &&
                    step.time !== undefined
                        ? step.time
                        : null,
                reps:
                    step.reps !== null && step.reps !== undefined
                        ? step.reps
                        : null,
                ex_cat: step.ex_cat,
                ex_id: step.ex_id,
                // With a percentage, the load it resolved to when last saved, shown as a hint
                weight:
                    step.weight != null
                        ? Math.round(fromKg(step.weight) * 10) / 10
                        : null,
                one_rm_pct: step.one_rm_pct ?? null,
                notes: step.notes && step.notes!.length > 0 ? step.notes : "",
                exercise: null,
            };
        }
    }

    public static validateSteps(steps: WorkoutStepData[]): boolean {
        return (
            steps.length > 0 &&
            steps.every((step) =>
                WorkoutUtils.isStepGroup(step)
                    ? step.laps >= 1 && WorkoutUtils.validateSteps(step.wrapped)
                    : WorkoutUtils.validateLeaf(step),
            )
        );
    }

    // Leftover fields on rest steps are not checked here, they're dropped before sending to the backend
    public static leafErrors(leaf: LeafStep): LeafErrors {
        const isActive = leaf.kind != StepType.Rest;
        return {
            time: leaf.time != null && leaf.time <= 0,
            // Only plain exercises require one, warm-ups and the like may go without
            exercise:
                leaf.kind == StepType.Exercise &&
                (leaf.ex_cat == null || leaf.ex_id == null),
            weight:
                isActive &&
                leaf.one_rm_pct == null &&
                leaf.weight != null &&
                leaf.weight < 0,
            oneRmPct:
                isActive &&
                leaf.one_rm_pct != null &&
                (!Number.isInteger(leaf.one_rm_pct) ||
                    leaf.one_rm_pct < 1 ||
                    leaf.one_rm_pct > 100),
            reps: isActive && leaf.reps != null && leaf.reps < 1,
            rest:
                isActive &&
                typeof leaf.rest === "number" &&
                (leaf.rest < 1 || leaf.rest > MAX_TIME),
            notes: "",
        };
    }

    /**
     * Moves each rest step that directly follows an active step into that step's `rest`, so the
     * editor shows it as an option of the step. Rests that can't be attached (first in their
     * container, after a group or another rest) or that carry notes stay as standalone steps.
     */
    public static foldRests(steps: WorkoutStepData[]): WorkoutStepData[] {
        const result: WorkoutStepData[] = [];
        for (const step of steps) {
            if (WorkoutUtils.isStepGroup(step)) {
                result.push({
                    ...step,
                    wrapped: WorkoutUtils.foldRests(step.wrapped),
                });
                continue;
            }
            const prev = result[result.length - 1];
            if (
                step.kind == StepType.Rest &&
                !step.notes &&
                prev !== undefined &&
                !WorkoutUtils.isStepGroup(prev) &&
                prev.kind != StepType.Rest &&
                prev.rest == null
            ) {
                result[result.length - 1] = {
                    ...prev,
                    rest: step.time ?? "lap",
                };
            } else {
                result.push(step);
            }
        }
        return result;
    }

    /// Inverse of `foldRests`: every `rest` becomes a rest step right after its leaf.
    public static unfoldRests(steps: WorkoutStepData[]): WorkoutStepData[] {
        return steps.flatMap((step): WorkoutStepData[] => {
            if (WorkoutUtils.isStepGroup(step)) {
                return [
                    {
                        ...step,
                        wrapped: WorkoutUtils.unfoldRests(step.wrapped),
                    },
                ];
            }
            const { rest, ...leaf } = step;
            if (rest == null || leaf.kind == StepType.Rest) {
                return [leaf];
            }
            return [
                leaf,
                {
                    ...WorkoutUtils.DEFAULT_REST,
                    time: rest === "lap" ? null : rest,
                },
            ];
        });
    }

    private static validateLeaf(leaf: LeafStep): boolean {
        return !Object.values(WorkoutUtils.leafErrors(leaf)).some(Boolean);
    }

    public static toWorkoutSteps(
        steps: WorkoutStepData[],
        workout: number,
        toKg: (value: number) => number,
    ): WorkoutStep[] {
        const result: WorkoutStep[] = [];
        WorkoutUtils.appendWorkoutSteps(
            WorkoutUtils.unfoldRests(steps),
            workout,
            toKg,
            result,
        );
        return result;
    }

    // Steps are numbered in order; a group's repeat goes right after its last wrapped step
    private static appendWorkoutSteps(
        steps: WorkoutStepData[],
        workout: number,
        toKg: (value: number) => number,
        result: WorkoutStep[],
    ) {
        for (const step of steps) {
            if (WorkoutUtils.isStepGroup(step)) {
                const begin = result.length;
                WorkoutUtils.appendWorkoutSteps(
                    step.wrapped,
                    workout,
                    toKg,
                    result,
                );
                result.push({
                    workout,
                    idx: result.length,
                    kind: StepType.Repeat,
                    reps: step.laps,
                    begin_idx: begin,
                    ex_cat: null,
                    ex_id: null,
                    time: null,
                    weight: null,
                    one_rm_pct: null,
                    notes: "",
                    exercise: null,
                });
            } else {
                result.push(
                    WorkoutUtils.leafToWorkoutStep(
                        step,
                        workout,
                        result.length,
                        toKg,
                    ),
                );
            }
        }
    }

    private static leafToWorkoutStep(
        leaf: LeafStep,
        workout: number,
        idx: number,
        toKg: (value: number) => number,
    ): WorkoutStep {
        if (leaf.kind == StepType.Rest) {
            return {
                workout,
                idx: idx,
                kind: StepType.Rest,
                time: leaf.time,
                begin_idx: null,
                ex_cat: null,
                ex_id: null,
                reps: null,
                weight: null,
                one_rm_pct: null,
                notes:
                    leaf.notes !== null && leaf.notes.length > 0
                        ? leaf.notes
                        : null,
                exercise: null,
            };
        } else {
            return {
                workout,
                idx: idx,
                kind: leaf.kind,
                time: leaf.time,
                ex_cat: leaf.ex_cat,
                ex_id: leaf.ex_id,
                reps: leaf.reps,
                // The backend resolves percentage loads itself
                weight:
                    leaf.one_rm_pct == null && leaf.weight != null
                        ? leaf.weight > 0
                            ? Math.round(toKg(leaf.weight) * 10) / 10
                            : null
                        : null,
                one_rm_pct: leaf.one_rm_pct,
                begin_idx: null,
                notes:
                    leaf.notes !== null && leaf.notes.length > 0
                        ? leaf.notes
                        : null,
                exercise: null,
            };
        }
    }

    /**
     * `pct` percent of `oneRm`, rounded to the nearest multiple of `increment` (0.5 without one).
     * Mirrors `percent_load` in the backend, which resolves the load that is actually sent.
     */
    public static percentLoad(
        oneRm: number,
        pct: number,
        increment: number,
    ): number {
        const step = increment > 0 ? increment : 0.5;
        const load = (oneRm * pct) / 100;
        return Math.round(Math.round(load / step) * step * 10) / 10;
    }

    public static getDefaultLeaf(kind: StepType): LeafStep {
        switch (kind) {
            case StepType.Rest:
                return WorkoutUtils.DEFAULT_REST;
            case StepType.Cooldown:
                return WorkoutUtils.DEFAULT_COOLDOWN;
            case StepType.Exercise:
                return WorkoutUtils.DEFAULT_EXERCISE;
            case StepType.Recovery:
                return WorkoutUtils.DEFAULT_RECOVERY;
            case StepType.Warmup:
                return WorkoutUtils.DEFAULT_WARMUP;
            case StepType.Other:
            default:
                return WorkoutUtils.DEFAULT_OTHER;
        }
    }

    /// Seconds of rest every new rest, as a step or as an option of one, starts with
    public static DEFAULT_REST_TIME = 120;

    public static DEFAULT_REST: LeafStep = {
        kind: StepType.Rest,
        time: WorkoutUtils.DEFAULT_REST_TIME,
        ex_cat: null,
        ex_id: null,
        reps: null,
        weight: null,
        one_rm_pct: null,
        notes: "",
        exercise: null,
    };

    public static DEFAULT_EXERCISE: LeafStep = {
        kind: StepType.Exercise,
        time: null,
        ex_cat: null,
        ex_id: null,
        reps: 8,
        weight: 0,
        one_rm_pct: null,
        notes: "",
        exercise: null,
        rest: WorkoutUtils.DEFAULT_REST_TIME,
    };

    public static DEFAULT_WARMUP: LeafStep = {
        ...this.DEFAULT_EXERCISE,
        kind: StepType.Warmup,
    };

    public static DEFAULT_COOLDOWN: LeafStep = {
        ...this.DEFAULT_EXERCISE,
        kind: StepType.Cooldown,
    };

    public static DEFAULT_RECOVERY: LeafStep = {
        ...this.DEFAULT_EXERCISE,
        kind: StepType.Recovery,
    };

    public static DEFAULT_OTHER: LeafStep = {
        ...this.DEFAULT_EXERCISE,
        kind: StepType.Other,
    };

    public static DEFAULT_GROUP: StepGroup = {
        laps: 3,
        wrapped: [{ ...WorkoutUtils.DEFAULT_EXERCISE }],
    };
}
