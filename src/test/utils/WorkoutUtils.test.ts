import { describe, expect, it } from "vitest";
import { StepType, WorkoutStep } from "@/utils/backend/models";
import { WorkoutUtils } from "@/utils/WorkoutUtils";

const exerciseStep = (overrides: Partial<WorkoutStep>): WorkoutStep => ({
    workout: 1,
    idx: 0,
    kind: StepType.Exercise,
    begin_idx: null,
    ex_cat: 7,
    ex_id: 16,
    reps: null,
    time: null,
    weight: 16,
    one_rm_pct: null,
    notes: null,
    exercise: null,
    ...overrides,
});

const parse = (step: WorkoutStep) =>
    WorkoutUtils.parseWorkoutSteps([step], (kg) => kg);

describe("WorkoutUtils", () => {
    it("collects the muscles of the exercises, nested ones included, primary first", () => {
        const catalog = [
            {
                ex_cat: 0,
                ex_id: 1,
                primary_muscles: ["chest"],
                secondary_muscles: ["triceps"],
            },
            {
                ex_cat: 1,
                ex_id: 2,
                primary_muscles: ["triceps"],
                secondary_muscles: ["deltoids"],
            },
            {
                ex_cat: 2,
                ex_id: 3,
                primary_muscles: ["quadriceps"],
                secondary_muscles: [],
            },
        ];
        const leaf = (ex_cat: number | null, ex_id: number | null) => ({
            ...WorkoutUtils.DEFAULT_EXERCISE,
            ex_cat,
            ex_id,
        });

        const exercises = WorkoutUtils.stepExercises([
            leaf(1, 2),
            leaf(null, null),
            WorkoutUtils.DEFAULT_REST,
            {
                laps: 3,
                wrapped: [{ laps: 2, wrapped: [leaf(0, 1), leaf(1, 2)] }],
            },
            leaf(9, 9),
        ]);
        expect(exercises).toEqual([
            { ex_cat: 1, ex_id: 2 },
            { ex_cat: 0, ex_id: 1 },
            { ex_cat: 9, ex_id: 9 },
        ]);

        const worked = WorkoutUtils.workedMuscles(exercises, catalog);
        expect(worked.primary.sort()).toEqual(["chest", "triceps"]);
        expect(worked.secondary).toEqual(["deltoids"]);
        // Exercises missing from the catalog are left out
        expect(worked.exercises).toEqual([catalog[1], catalog[0]]);
    });

    it("only requires an exercise on plain exercise steps", () => {
        const noExercise = { ex_cat: null, ex_id: null };

        for (const kind of [
            StepType.Warmup,
            StepType.Cooldown,
            StepType.Recovery,
            StepType.Other,
        ]) {
            const steps = parse(exerciseStep({ ...noExercise, kind }));
            expect(steps[0]).toMatchObject({ kind });
            expect(WorkoutUtils.validateSteps(steps)).toBe(true);
        }

        const steps = parse(exerciseStep(noExercise));
        expect(WorkoutUtils.validateSteps(steps)).toBe(false);
    });

    it("drops a leftover zero time on rep-based exercises so they stay valid", () => {
        const steps = parse(exerciseStep({ reps: 30, time: 0 }));

        expect(steps[0]).toMatchObject({ reps: 30, time: null });
        expect(WorkoutUtils.validateSteps(steps)).toBe(true);
    });

    it("keeps the time, in seconds, on time-based exercises", () => {
        const steps = parse(exerciseStep({ time: 60 }));

        expect(steps[0]).toMatchObject({ reps: null, time: 60 });
        expect(WorkoutUtils.validateSteps(steps)).toBe(true);
    });

    it("rejects an exercise with no exercise selected", () => {
        const steps = [structuredClone(WorkoutUtils.DEFAULT_GROUP)];

        expect(WorkoutUtils.validateSteps(steps)).toBe(false);
    });

    it("round-trips nested repeats and root-level steps", () => {
        // warmup, then 3x [ex, 2x [ex, rest] ]
        const steps: WorkoutStep[] = [
            exerciseStep({ idx: 0, kind: StepType.Warmup }),
            exerciseStep({ idx: 1, ex_id: 1 }),
            exerciseStep({ idx: 2, ex_id: 2 }),
            exerciseStep({
                idx: 3,
                kind: StepType.Rest,
                ex_cat: null,
                ex_id: null,
                weight: null,
                time: 60,
            }),
            exerciseStep({
                idx: 4,
                kind: StepType.Repeat,
                begin_idx: 2,
                reps: 2,
                ex_cat: null,
                ex_id: null,
                weight: null,
            }),
            exerciseStep({
                idx: 5,
                kind: StepType.Repeat,
                begin_idx: 1,
                reps: 3,
                ex_cat: null,
                ex_id: null,
                weight: null,
            }),
        ];

        const parsed = WorkoutUtils.parseWorkoutSteps(steps, (kg) => kg);

        expect(parsed).toHaveLength(2);
        expect(parsed[0]).toMatchObject({ kind: StepType.Warmup });
        expect(parsed[1]).toMatchObject({
            laps: 3,
            wrapped: [
                { kind: StepType.Exercise, ex_id: 1 },
                {
                    laps: 2,
                    wrapped: [
                        { kind: StepType.Exercise, ex_id: 2 },
                        { kind: StepType.Rest, time: 60 },
                    ],
                },
            ],
        });
        expect(WorkoutUtils.validateSteps(parsed)).toBe(true);

        const written = WorkoutUtils.toWorkoutSteps(parsed, 1, (kg) => kg);
        expect(
            written.map(({ idx, kind, begin_idx, reps }) => ({
                idx,
                kind,
                begin_idx,
                reps,
            })),
        ).toEqual(
            steps.map(({ idx, kind, begin_idx, reps }) => ({
                idx,
                kind,
                begin_idx,
                reps,
            })),
        );
    });

    it("sends percentage loads without a weight, for the backend to resolve", () => {
        const steps = parse(
            exerciseStep({ reps: 5, weight: 84, one_rm_pct: 70 }),
        );

        expect(steps[0]).toMatchObject({ one_rm_pct: 70, weight: 84 });
        expect(WorkoutUtils.validateSteps(steps)).toBe(true);

        const [written] = WorkoutUtils.toWorkoutSteps(steps, 1, (kg) => kg);
        expect(written).toMatchObject({ one_rm_pct: 70, weight: null });
    });

    it("rounds percentage loads to the exercise increment like the backend", () => {
        expect(WorkoutUtils.percentLoad(120, 70, 2.5)).toBe(85);
        expect(WorkoutUtils.percentLoad(120, 70, 1.25)).toBe(83.8);
        expect(WorkoutUtils.percentLoad(101, 50, 0)).toBe(50.5);
    });

    it("rejects percentages outside 1-100 or with decimals", () => {
        for (const one_rm_pct of [0, 101, 72.5]) {
            const steps = parse(exerciseStep({ reps: 5, one_rm_pct }));
            expect(WorkoutUtils.validateSteps(steps)).toBe(false);
        }
    });

    const restStep = (overrides: Partial<WorkoutStep>): WorkoutStep =>
        exerciseStep({
            kind: StepType.Rest,
            ex_cat: null,
            ex_id: null,
            weight: null,
            ...overrides,
        });

    const repeatStep = (overrides: Partial<WorkoutStep>): WorkoutStep =>
        exerciseStep({
            kind: StepType.Repeat,
            ex_cat: null,
            ex_id: null,
            weight: null,
            ...overrides,
        });

    const fold = (steps: WorkoutStep[]) =>
        WorkoutUtils.foldRests(
            WorkoutUtils.parseWorkoutSteps(steps, (kg) => kg),
        );

    it("folds a rest into the step before it, by time or lap button", () => {
        const folded = fold([
            exerciseStep({ idx: 0, reps: 10 }),
            restStep({ idx: 1, time: 90 }),
            exerciseStep({ idx: 2, reps: 8, kind: StepType.Warmup }),
            restStep({ idx: 3, time: null }),
        ]);

        expect(folded).toHaveLength(2);
        expect(folded[0]).toMatchObject({ kind: StepType.Exercise, rest: 90 });
        expect(folded[1]).toMatchObject({ kind: StepType.Warmup, rest: "lap" });
        expect(WorkoutUtils.validateSteps(folded)).toBe(true);
    });

    it("keeps rests that can't be attached as standalone steps", () => {
        // 2x [rest, ex, rest, rest], rest, rest with notes after an exercise
        const folded = fold([
            restStep({ idx: 0, time: 30 }),
            exerciseStep({ idx: 1, reps: 10 }),
            restStep({ idx: 2, time: 60 }),
            restStep({ idx: 3, time: 45 }),
            repeatStep({ idx: 4, begin_idx: 0, reps: 2 }),
            restStep({ idx: 5, time: 120 }),
            exerciseStep({ idx: 6, reps: 10 }),
            restStep({ idx: 7, time: 60, notes: "breathe" }),
        ]);

        expect(folded).toMatchObject([
            {
                laps: 2,
                wrapped: [
                    { kind: StepType.Rest, time: 30 },
                    { kind: StepType.Exercise, rest: 60 },
                    { kind: StepType.Rest, time: 45 },
                ],
            },
            { kind: StepType.Rest, time: 120 },
            { kind: StepType.Exercise },
            { kind: StepType.Rest, time: 60, notes: "breathe" },
        ]);
        expect(folded[2]).not.toHaveProperty("rest");
    });

    it("writes folded rests back as the same rest steps", () => {
        // warmup + rest, then 3x [ex + rest, 2x [ex, ex + lap rest] ]
        const steps: WorkoutStep[] = [
            exerciseStep({ idx: 0, kind: StepType.Warmup, reps: 15 }),
            restStep({ idx: 1, time: 60 }),
            exerciseStep({ idx: 2, ex_id: 1, reps: 12 }),
            restStep({ idx: 3, time: 120 }),
            exerciseStep({ idx: 4, ex_id: 2, reps: 10 }),
            exerciseStep({ idx: 5, ex_id: 3, reps: 10 }),
            restStep({ idx: 6, time: null }),
            repeatStep({ idx: 7, begin_idx: 4, reps: 2 }),
            repeatStep({ idx: 8, begin_idx: 2, reps: 3 }),
        ];

        const written = WorkoutUtils.toWorkoutSteps(fold(steps), 1, (kg) => kg);

        const shape = ({ idx, kind, begin_idx, reps, time }: WorkoutStep) => ({
            idx,
            kind,
            begin_idx,
            reps,
            time,
        });
        expect(written.map(shape)).toEqual(steps.map(shape));
    });

    it("rejects rest times outside 0:01-99:59", () => {
        for (const rest of [0, 6000]) {
            const steps = [
                {
                    ...WorkoutUtils.DEFAULT_EXERCISE,
                    ex_cat: 7,
                    ex_id: 16,
                    rest,
                },
            ];
            expect(WorkoutUtils.validateSteps(steps)).toBe(false);
        }
        const steps = [
            {
                ...WorkoutUtils.DEFAULT_EXERCISE,
                ex_cat: 7,
                ex_id: 16,
                rest: 5999,
            },
        ];
        expect(WorkoutUtils.validateSteps(steps)).toBe(true);
    });

    it("rejects a nested repeat with an invalid step inside", () => {
        const group = structuredClone(WorkoutUtils.DEFAULT_GROUP);
        const steps = [{ laps: 2, wrapped: [group] }];

        expect(WorkoutUtils.validateSteps(steps)).toBe(false);
    });
});
