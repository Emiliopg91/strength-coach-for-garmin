import { StepType, WorkoutStep } from "./backend/models";

/// Rest after an active step in the editor: seconds, the lap button or none
export type RestOption = number | "lap" | null;

/// `rest` only lives in the editor; it's stored as a separate rest step right after the leaf
export type LeafStep = Omit<WorkoutStep, "beginIdx" | "idx"> & {
    rest?: RestOption;
    /// Only in the editor, for a warm-up made of ramp-up sets: each is stored as a warm-up of its
    /// own, with the exercise and rest of the leaf, whose own reps and load don't count
    rampUp?: RampUpSet[];
};

/// Set of a ramp-up, with a weight or a percentage of the 1RM, the same for all its sets
export type RampUpSet = Pick<
    LeafStep,
    "reps" | "weight" | "oneRmPct" | "notes"
>;

// Groups may wrap other groups (nested repeats)
export interface StepGroup {
    laps: number;
    wrapped: WorkoutStepData[];
}

export type WorkoutStepData = LeafStep | StepGroup;

/// An exercise, by category and id
export interface ExerciseKey {
    exCat: number;
    exId: number;
}

/// An exercise with the muscles it works, as the catalog brings it
export interface ExerciseMuscles extends ExerciseKey {
    primaryMuscles: string[];
    secondaryMuscles: string[];
}

/// An exercise with its average seconds per repetition, null if it was never performed
export interface ExerciseRepTime extends ExerciseKey {
    repTime: number | null;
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
// Seconds, for the exercises never performed and the steps without exercise. The backend has the same
// one for the estimate of the sessions (`activity_step.rs`)
const DEFAULT_TIME_PER_REP = 4.5;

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
     * Estimated duration in seconds of the editor steps: reps are counted at the average time of
     * their exercise in `catalog`, or at DEFAULT_TIME_PER_REP without one, and lap-button
     * steps/rests add nothing.
     */
    public static calculateTime(
        steps: WorkoutStepData[],
        catalog: ExerciseRepTime[],
    ): number {
        const repTimes = new Map(
            catalog.map((e) => [`${e.exCat}-${e.exId}`, e.repTime]),
        );
        return WorkoutUtils.calculateTimeSteps(steps, repTimes);
    }

    private static calculateTimeSteps(
        steps: WorkoutStepData[],
        repTimes: Map<string, number | null>,
    ): number {
        let total = 0;

        for (const step of steps) {
            total += WorkoutUtils.isStepGroup(step)
                ? step.laps *
                  WorkoutUtils.calculateTimeSteps(step.wrapped, repTimes)
                : WorkoutUtils.calculateTimeLeaf(step, repTimes);
        }

        return total;
    }

    private static calculateTimeLeaf(
        leaf: LeafStep,
        repTimes: Map<string, number | null>,
    ): number {
        if (leaf.rampUp) {
            return WorkoutUtils.calculateTimeSteps(
                WorkoutUtils.unfoldRampUp(leaf),
                repTimes,
            );
        }

        let time = 0;

        if (leaf.time) {
            time = leaf.time;
        } else if (leaf.kind != StepType.Rest && leaf.reps) {
            time =
                leaf.reps *
                (repTimes.get(`${leaf.exCat}-${leaf.exId}`) ??
                    DEFAULT_TIME_PER_REP);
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
        if (leaf.rampUp) {
            return WorkoutUtils.calculateWeight(
                WorkoutUtils.unfoldRampUp(leaf),
            );
        }

        let weight = 0;

        if (leaf.reps && leaf.weight) {
            weight += leaf.reps * leaf.weight;
        }

        return weight;
    }

    /**
     * Position in the steps sent to the backend (`toWorkoutSteps`) where each of the editor steps
     * begins, with one more for where the last ends.
     */
    public static stepOffsets(steps: WorkoutStepData[]): number[] {
        const size = (step: WorkoutStepData): number =>
            WorkoutUtils.isStepGroup(step)
                ? step.wrapped.reduce((sum, s) => sum + size(s), 0) + 1
                : // Each ramp-up set becomes a step, and each folded rest another
                  (step.rampUp?.length ?? 1) *
                  (step.rest != null && step.kind != StepType.Rest ? 2 : 1);
        const offsets = [0];
        for (const step of steps) {
            offsets.push(offsets[offsets.length - 1] + size(step));
        }
        return offsets;
    }

    /** Exercises of the editor steps, nested ones included, each once in order of appearance. */
    public static stepExercises(steps: WorkoutStepData[]): ExerciseKey[] {
        const exercises = new Map<string, ExerciseKey>();
        const collect = (steps: WorkoutStepData[]) => {
            for (const step of steps) {
                if (WorkoutUtils.isStepGroup(step)) {
                    collect(step.wrapped);
                } else if (step.exCat != null && step.exId != null) {
                    exercises.set(`${step.exCat}-${step.exId}`, {
                        exCat: step.exCat,
                        exId: step.exId,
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
        const byKey = new Map(catalog.map((e) => [`${e.exCat}-${e.exId}`, e]));
        const found = exercises.flatMap((e) => {
            const entry = byKey.get(`${e.exCat}-${e.exId}`);
            return entry ? [entry] : [];
        });

        const primary = new Set(found.flatMap((e) => e.primaryMuscles));
        const secondary = new Set(found.flatMap((e) => e.secondaryMuscles));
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

    // Walks backwards: a repeat closes its group, which spans from its beginIdx up to itself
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
                        (ws) => ws.idx >= elem.beginIdx! && ws.idx < elem.idx,
                    ),
                    fromKg,
                );
                const element: StepGroup = {
                    laps,
                    wrapped,
                };
                elements.push(element);
                localSteps = localSteps.filter((ws) => ws.idx < elem.beginIdx!);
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
                exCat: null,
                exId: null,
                weight: null,
                oneRmPct: null,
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
                exCat: step.exCat,
                exId: step.exId,
                // With a percentage, the load it resolved to when last saved, shown as a hint
                weight:
                    step.weight != null
                        ? Math.round(fromKg(step.weight) * 10) / 10
                        : null,
                oneRmPct: step.oneRmPct ?? null,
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
                (leaf.exCat == null || leaf.exId == null),
            weight:
                isActive &&
                leaf.oneRmPct == null &&
                leaf.weight != null &&
                leaf.weight < 0,
            oneRmPct:
                isActive &&
                leaf.oneRmPct != null &&
                (!Number.isInteger(leaf.oneRmPct) ||
                    leaf.oneRmPct < 1 ||
                    leaf.oneRmPct > 100),
            reps: isActive && leaf.reps != null && leaf.reps < 1,
            rest:
                isActive &&
                typeof leaf.rest === "number" &&
                (leaf.rest < 1 || leaf.rest > MAX_TIME),
            notes: "",
        };
    }

    /** Fields of a ramp-up set that would block saving: unlike other steps, it needs a load. */
    public static rampUpSetErrors(
        set: RampUpSet,
    ): Pick<LeafErrors, "reps" | "weight" | "oneRmPct"> {
        const { reps, weight, oneRmPct } = WorkoutUtils.leafErrors({
            ...WorkoutUtils.DEFAULT_WARMUP,
            ...set,
        });
        return {
            reps: reps || set.reps == null,
            weight: weight || (set.oneRmPct == null && !set.weight),
            oneRmPct,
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

    /** Steps as the editor shows them, with the rests and the ramp-ups folded. */
    public static foldSteps(steps: WorkoutStepData[]): WorkoutStepData[] {
        return WorkoutUtils.foldRampUps(WorkoutUtils.foldRests(steps));
    }

    /**
     * Joins the consecutive warm-ups of an exercise by reps, with the same rest and all loaded
     * either by weight or by a percentage, into a single one with ramp-up sets.
     */
    private static foldRampUps(steps: WorkoutStepData[]): WorkoutStepData[] {
        const result: WorkoutStepData[] = [];
        let run: LeafStep[] = [];
        const flush = () => {
            result.push(
                ...(run.length > 1 ? [WorkoutUtils.toRampUp(run)] : run),
            );
            run = [];
        };

        for (const step of steps) {
            if (WorkoutUtils.isStepGroup(step)) {
                flush();
                result.push({
                    ...step,
                    wrapped: WorkoutUtils.foldRampUps(step.wrapped),
                });
                continue;
            }
            const canRamp =
                step.kind == StepType.Warmup &&
                step.exCat != null &&
                step.exId != null &&
                step.reps != null &&
                (step.oneRmPct != null || (step.weight ?? 0) > 0);
            const first = run[0];
            if (
                !canRamp ||
                (first !== undefined &&
                    (first.exCat != step.exCat ||
                        first.exId != step.exId ||
                        (first.rest ?? null) !== (step.rest ?? null) ||
                        (first.oneRmPct == null) != (step.oneRmPct == null)))
            ) {
                flush();
            }
            if (canRamp) {
                run.push(step);
            } else {
                result.push(step);
            }
        }
        flush();
        return result;
    }

    private static toRampUp(sets: LeafStep[]): LeafStep {
        return {
            ...WorkoutUtils.DEFAULT_RAMP_UP,
            exCat: sets[0].exCat,
            exId: sets[0].exId,
            rest: sets[0].rest ?? null,
            rampUp: sets.map(({ reps, weight, oneRmPct, notes }) => ({
                reps,
                weight,
                oneRmPct,
                notes,
            })),
        };
    }

    /// Inverse of `foldRampUps` for a leaf: a warm-up for each of its sets, or itself without them.
    private static unfoldRampUp(leaf: LeafStep): LeafStep[] {
        const { rampUp, ...step } = leaf;
        return rampUp?.map((set) => ({ ...step, ...set })) ?? [leaf];
    }

    /** Next set to add to a ramp-up: as the last one, 10 % heavier if by percentage. */
    public static nextRampUpSet(sets: RampUpSet[]): RampUpSet {
        const last = sets[sets.length - 1];
        return {
            reps: last.reps,
            weight: null,
            oneRmPct:
                last.oneRmPct == null
                    ? null
                    : Math.min(last.oneRmPct + 10, 100),
            notes: "",
        };
    }

    /**
     * The sets loaded by percentage, with the default ones as far as there are, or by weight, left
     * to be typed. Their notes, that may tell the load, are dropped.
     */
    public static rampUpLoadedBy(
        sets: RampUpSet[],
        percentage: boolean,
    ): RampUpSet[] {
        const defaults = WorkoutUtils.DEFAULT_RAMP_UP.rampUp!;
        return sets.map((set, idx) => ({
            ...set,
            weight: null,
            oneRmPct: percentage
                ? (defaults[idx] ?? defaults[defaults.length - 1]).oneRmPct
                : null,
            notes: "",
        }));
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
            if (step.rampUp) {
                return WorkoutUtils.unfoldRests(
                    WorkoutUtils.unfoldRampUp(step),
                );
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
        if (leaf.rampUp) {
            return (
                leaf.rampUp.length > 0 &&
                leaf.exCat != null &&
                leaf.exId != null &&
                !WorkoutUtils.leafErrors(leaf).rest &&
                leaf.rampUp.every(
                    (set) =>
                        !Object.values(WorkoutUtils.rampUpSetErrors(set)).some(
                            Boolean,
                        ),
                )
            );
        }
        return !Object.values(WorkoutUtils.leafErrors(leaf)).some(Boolean);
    }

    public static toWorkoutSteps(
        steps: WorkoutStepData[],
        toKg: (value: number) => number,
    ): WorkoutStep[] {
        const result: WorkoutStep[] = [];
        WorkoutUtils.appendWorkoutSteps(
            WorkoutUtils.unfoldRests(steps),
            toKg,
            result,
        );
        return result;
    }

    // Steps are numbered in order; a group's repeat goes right after its last wrapped step
    private static appendWorkoutSteps(
        steps: WorkoutStepData[],
        toKg: (value: number) => number,
        result: WorkoutStep[],
    ) {
        for (const step of steps) {
            if (WorkoutUtils.isStepGroup(step)) {
                const begin = result.length;
                WorkoutUtils.appendWorkoutSteps(step.wrapped, toKg, result);
                result.push({
                    idx: result.length,
                    kind: StepType.Repeat,
                    reps: step.laps,
                    beginIdx: begin,
                    exCat: null,
                    exId: null,
                    time: null,
                    weight: null,
                    oneRmPct: null,
                    notes: "",
                    exercise: null,
                });
            } else {
                result.push(
                    WorkoutUtils.leafToWorkoutStep(step, result.length, toKg),
                );
            }
        }
    }

    private static leafToWorkoutStep(
        leaf: LeafStep,
        idx: number,
        toKg: (value: number) => number,
    ): WorkoutStep {
        if (leaf.kind == StepType.Rest) {
            return {
                idx: idx,
                kind: StepType.Rest,
                time: leaf.time,
                beginIdx: null,
                exCat: null,
                exId: null,
                reps: null,
                weight: null,
                oneRmPct: null,
                notes:
                    leaf.notes !== null && leaf.notes.length > 0
                        ? leaf.notes
                        : null,
                exercise: null,
            };
        } else {
            return {
                idx: idx,
                kind: leaf.kind,
                time: leaf.time,
                exCat: leaf.exCat,
                exId: leaf.exId,
                reps: leaf.reps,
                // The backend resolves percentage loads itself
                weight:
                    leaf.oneRmPct == null && leaf.weight != null
                        ? leaf.weight > 0
                            ? Math.round(toKg(leaf.weight) * 10) / 10
                            : null
                        : null,
                oneRmPct: leaf.oneRmPct,
                beginIdx: null,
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
     * Mirrors `percent_load` in the backend, which resolves the load that is actually sent. Not for
     * warm-ups, whose load the backend tells (`getWarmupLoads`).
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
        exCat: null,
        exId: null,
        reps: null,
        weight: null,
        oneRmPct: null,
        notes: "",
        exercise: null,
    };

    public static DEFAULT_EXERCISE: LeafStep = {
        kind: StepType.Exercise,
        time: null,
        exCat: null,
        exId: null,
        reps: 8,
        weight: 0,
        oneRmPct: null,
        notes: "",
        exercise: null,
        rest: WorkoutUtils.DEFAULT_REST_TIME,
    };

    public static DEFAULT_WARMUP: LeafStep = {
        ...this.DEFAULT_EXERCISE,
        kind: StepType.Warmup,
    };

    public static DEFAULT_RAMP_UP: LeafStep = {
        ...this.DEFAULT_WARMUP,
        reps: null,
        weight: null,
        rest: 60,
        rampUp: [
            { reps: 8, weight: null, oneRmPct: 40, notes: "" },
            { reps: 5, weight: null, oneRmPct: 55, notes: "" },
            { reps: 3, weight: null, oneRmPct: 70, notes: "" },
        ],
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
