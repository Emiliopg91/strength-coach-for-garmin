import { describe, expect, it } from "vitest";
import { StepType, WorkoutStep } from "@/utils/backend/models";
import { WorkoutUtils } from "@/utils/WorkoutUtils";

const exerciseStep = (overrides: Partial<WorkoutStep>): WorkoutStep => ({
    idx: 0,
    kind: StepType.Exercise,
    beginIdx: null,
    exCat: 7,
    exId: 16,
    reps: null,
    time: null,
    weight: 16,
    oneRmPct: null,
    notes: null,
    exercise: null,
    ...overrides,
});

const parse = (step: WorkoutStep) =>
    WorkoutUtils.parseWorkoutSteps([step], (kg) => kg);

describe("WorkoutUtils", () => {
    it("estimates the time with the average of each exercise, 4.5 s per rep without one", () => {
        const catalog = [
            { exCat: 0, exId: 1, repTime: 8 },
            { exCat: 1, exId: 2, repTime: null },
        ];
        const leaf = (exCat: number | null, exId: number | null) => ({
            ...WorkoutUtils.DEFAULT_EXERCISE,
            exCat,
            exId,
            reps: 10,
            time: null,
            rest: null,
        });
        const time = (step: Parameters<typeof WorkoutUtils.calculateTime>[0]) =>
            WorkoutUtils.calculateTime(step, catalog);

        expect(time([leaf(0, 1)])).toBe(80);
        // Never performed, missing from the catalog and without exercise
        expect(time([leaf(1, 2)])).toBe(45);
        expect(time([leaf(9, 9)])).toBe(45);
        expect(time([leaf(null, null)])).toBe(45);
        // A programmed time wins; rests and laps count as before
        expect(time([{ ...leaf(0, 1), reps: null, time: 30 }])).toBe(30);
        expect(
            time([{ laps: 3, wrapped: [{ ...leaf(0, 1), rest: 60 }] }]),
        ).toBe(420);
    });

    it("collects the muscles of the exercises, nested ones included, primary first", () => {
        const catalog = [
            {
                exCat: 0,
                exId: 1,
                primaryMuscles: ["chest"],
                secondaryMuscles: ["triceps"],
            },
            {
                exCat: 1,
                exId: 2,
                primaryMuscles: ["triceps"],
                secondaryMuscles: ["deltoids"],
            },
            {
                exCat: 2,
                exId: 3,
                primaryMuscles: ["quadriceps"],
                secondaryMuscles: [],
            },
        ];
        const leaf = (exCat: number | null, exId: number | null) => ({
            ...WorkoutUtils.DEFAULT_EXERCISE,
            exCat,
            exId,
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
            { exCat: 1, exId: 2 },
            { exCat: 0, exId: 1 },
            { exCat: 9, exId: 9 },
        ]);

        const worked = WorkoutUtils.workedMuscles(exercises, catalog);
        expect(worked.primary.sort()).toEqual(["chest", "triceps"]);
        expect(worked.secondary).toEqual(["deltoids"]);
        // Exercises missing from the catalog are left out
        expect(worked.exercises).toEqual([catalog[1], catalog[0]]);
    });

    it("only requires an exercise on plain exercise steps", () => {
        const noExercise = { exCat: null, exId: null };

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
            exerciseStep({ idx: 1, exId: 1 }),
            exerciseStep({ idx: 2, exId: 2 }),
            exerciseStep({
                idx: 3,
                kind: StepType.Rest,
                exCat: null,
                exId: null,
                weight: null,
                time: 60,
            }),
            exerciseStep({
                idx: 4,
                kind: StepType.Repeat,
                beginIdx: 2,
                reps: 2,
                exCat: null,
                exId: null,
                weight: null,
            }),
            exerciseStep({
                idx: 5,
                kind: StepType.Repeat,
                beginIdx: 1,
                reps: 3,
                exCat: null,
                exId: null,
                weight: null,
            }),
        ];

        const parsed = WorkoutUtils.parseWorkoutSteps(steps, (kg) => kg);

        expect(parsed).toHaveLength(2);
        expect(parsed[0]).toMatchObject({ kind: StepType.Warmup });
        expect(parsed[1]).toMatchObject({
            laps: 3,
            wrapped: [
                { kind: StepType.Exercise, exId: 1 },
                {
                    laps: 2,
                    wrapped: [
                        { kind: StepType.Exercise, exId: 2 },
                        { kind: StepType.Rest, time: 60 },
                    ],
                },
            ],
        });
        expect(WorkoutUtils.validateSteps(parsed)).toBe(true);

        const written = WorkoutUtils.toWorkoutSteps(parsed, (kg) => kg);
        expect(WorkoutUtils.stepOffsets(parsed)).toEqual([
            0,
            1,
            written.length,
        ]);
        // A folded rest takes a step of its own
        const folded = WorkoutUtils.foldRests(parsed);
        expect(WorkoutUtils.stepOffsets(folded)).toEqual([
            0,
            1,
            WorkoutUtils.toWorkoutSteps(folded, (kg) => kg).length,
        ]);
        expect(
            written.map(({ idx, kind, beginIdx, reps }) => ({
                idx,
                kind,
                beginIdx,
                reps,
            })),
        ).toEqual(
            steps.map(({ idx, kind, beginIdx, reps }) => ({
                idx,
                kind,
                beginIdx,
                reps,
            })),
        );
    });

    it("sends percentage loads without a weight, for the backend to resolve", () => {
        const steps = parse(
            exerciseStep({ reps: 5, weight: 84, oneRmPct: 70 }),
        );

        expect(steps[0]).toMatchObject({ oneRmPct: 70, weight: 84 });
        expect(WorkoutUtils.validateSteps(steps)).toBe(true);

        const [written] = WorkoutUtils.toWorkoutSteps(steps, (kg) => kg);
        expect(written).toMatchObject({ oneRmPct: 70, weight: null });
    });

    it("rounds percentage loads to the exercise increment like the backend", () => {
        expect(WorkoutUtils.percentLoad(120, 70, 2.5)).toBe(85);
        expect(WorkoutUtils.percentLoad(120, 70, 1.25)).toBe(83.8);
        expect(WorkoutUtils.percentLoad(101, 50, 0)).toBe(50.5);
    });

    it("rejects percentages outside 1-100 or with decimals", () => {
        for (const oneRmPct of [0, 101, 72.5]) {
            const steps = parse(exerciseStep({ reps: 5, oneRmPct }));
            expect(WorkoutUtils.validateSteps(steps)).toBe(false);
        }
    });

    const restStep = (overrides: Partial<WorkoutStep>): WorkoutStep =>
        exerciseStep({
            kind: StepType.Rest,
            exCat: null,
            exId: null,
            weight: null,
            ...overrides,
        });

    const repeatStep = (overrides: Partial<WorkoutStep>): WorkoutStep =>
        exerciseStep({
            kind: StepType.Repeat,
            exCat: null,
            exId: null,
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
            repeatStep({ idx: 4, beginIdx: 0, reps: 2 }),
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
            exerciseStep({ idx: 2, exId: 1, reps: 12 }),
            restStep({ idx: 3, time: 120 }),
            exerciseStep({ idx: 4, exId: 2, reps: 10 }),
            exerciseStep({ idx: 5, exId: 3, reps: 10 }),
            restStep({ idx: 6, time: null }),
            repeatStep({ idx: 7, beginIdx: 4, reps: 2 }),
            repeatStep({ idx: 8, beginIdx: 2, reps: 3 }),
        ];

        const written = WorkoutUtils.toWorkoutSteps(fold(steps), (kg) => kg);

        const shape = ({ idx, kind, beginIdx, reps, time }: WorkoutStep) => ({
            idx,
            kind,
            beginIdx,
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
                    exCat: 7,
                    exId: 16,
                    rest,
                },
            ];
            expect(WorkoutUtils.validateSteps(steps)).toBe(false);
        }
        const steps = [
            {
                ...WorkoutUtils.DEFAULT_EXERCISE,
                exCat: 7,
                exId: 16,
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

    const warmup = (overrides: Partial<WorkoutStep>): WorkoutStep =>
        exerciseStep({
            kind: StepType.Warmup,
            weight: null,
            oneRmPct: 40,
            reps: 8,
            ...overrides,
        });

    const foldAll = (steps: WorkoutStep[]) =>
        WorkoutUtils.foldSteps(
            WorkoutUtils.parseWorkoutSteps(steps, (kg) => kg),
        );

    it("folds the warm-ups alike into sets of one and writes them back as they were", () => {
        // 3 warm-ups with their rests, then 3x [ex + rest]
        const steps: WorkoutStep[] = [
            warmup({ idx: 0, notes: "(5)---(5)" }),
            restStep({ idx: 1, time: 60 }),
            warmup({ idx: 2, reps: 5, oneRmPct: 55 }),
            restStep({ idx: 3, time: 60 }),
            warmup({ idx: 4, reps: 3, oneRmPct: 70 }),
            restStep({ idx: 5, time: 60 }),
            exerciseStep({ idx: 6, reps: 8 }),
            restStep({ idx: 7, time: 120 }),
            repeatStep({ idx: 8, beginIdx: 6, reps: 3 }),
        ];
        const folded = foldAll(steps);

        expect(folded).toHaveLength(2);
        expect(folded[0]).toMatchObject({
            kind: StepType.Warmup,
            rest: 60,
            sets: [
                { reps: 8, oneRmPct: 40, notes: "(5)---(5)" },
                { reps: 5, oneRmPct: 55 },
                { reps: 3, oneRmPct: 70 },
            ],
        });
        expect(WorkoutUtils.validateSteps(folded)).toBe(true);
        expect(WorkoutUtils.stepOffsets(folded)).toEqual([0, 6, 9]);

        const shape = (step: WorkoutStep) => ({
            ...step,
            notes: step.notes || null,
        });
        expect(
            WorkoutUtils.toWorkoutSteps(folded, (kg) => kg).map(shape),
        ).toEqual(steps.map(shape));
    });

    it("estimates the sets of a warm-up as their separate warm-ups", () => {
        const steps = [
            warmup({ idx: 0, oneRmPct: null, weight: 20, reps: 10 }),
            restStep({ idx: 1, time: 60 }),
            warmup({ idx: 2, oneRmPct: null, weight: 40, reps: 5 }),
            restStep({ idx: 3, time: 60 }),
        ];
        const folded = foldAll(steps);

        expect(folded).toHaveLength(1);
        expect(WorkoutUtils.calculateWeight(folded)).toBe(400);
        expect(WorkoutUtils.calculateTime(folded, [])).toBe(15 * 4.5 + 120);
    });

    it("keeps apart the warm-ups that differ in more than the set", () => {
        const others: Partial<WorkoutStep>[] = [
            { exId: 17 },
            { exCat: null, exId: null, oneRmPct: null },
            { kind: StepType.Cooldown },
        ];
        for (const other of others) {
            const folded = foldAll([
                warmup({ idx: 0 }),
                warmup({ idx: 1, ...other }),
            ]);
            expect(folded).toHaveLength(2);
        }
        // Different rests
        expect(
            foldAll([
                warmup({ idx: 0 }),
                restStep({ idx: 1, time: 60 }),
                warmup({ idx: 2 }),
            ]),
        ).toHaveLength(2);
    });

    it("folds warm-ups with any limit and load, with or without exercise", () => {
        const sets: Partial<WorkoutStep>[] = [
            { oneRmPct: null, reps: null, time: 300 },
            { oneRmPct: null, reps: null },
            { oneRmPct: null, weight: 20 },
        ];
        for (const key of [{}, { exCat: null, exId: null }]) {
            const folded = foldAll(
                sets.map((set, idx) => warmup({ idx, ...set, ...key })),
            );
            expect(folded).toHaveLength(1);
            expect(folded[0]).toMatchObject({
                sets: [
                    { reps: null, time: 300, weight: null },
                    { reps: null, time: null, weight: null },
                    { reps: 8, time: null, weight: 20 },
                ],
            });
            expect(WorkoutUtils.validateSteps(folded)).toBe(true);
        }
    });

    it("adds sets to a warm-up and goes back to a single one", () => {
        const leaf = {
            ...WorkoutUtils.DEFAULT_WARMUP,
            exCat: 7,
            exId: 16,
            weight: null,
            oneRmPct: 95,
            notes: "(5)---(5)",
        };
        const next = WorkoutUtils.nextSet(leaf);
        expect(next).toMatchObject({ reps: 8, oneRmPct: 100, notes: "" });

        const several = WorkoutUtils.withSets(leaf, [leaf, next]);
        expect(WorkoutUtils.leafSets(several)).toEqual([leaf, next]);
        // The editor compares them as JSON to know whether something changed
        expect(JSON.stringify(WorkoutUtils.withSets(several, [leaf]))).toBe(
            JSON.stringify(leaf),
        );
    });

    it("rejects a warm-up with an invalid set", () => {
        const leaf = { ...WorkoutUtils.DEFAULT_WARMUP };
        const steps = [
            WorkoutUtils.withSets(leaf, [leaf, { ...leaf, reps: 0 }]),
        ];
        expect(WorkoutUtils.validateSteps(steps)).toBe(false);
    });
});
