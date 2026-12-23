import { describe, expect, it } from "vitest";
import { NewActivitySet, StepType } from "@/utils/backend/models";
import { NewActivityUtils } from "@/utils/NewActivityUtils";

const NOW = new Date(2026, 11, 23, 18, 30, 45);
const same = (value: number) => value;

const benchSet: NewActivitySet = {
    exCat: 0,
    exId: 1,
    kind: StepType.Exercise,
    reps: 8,
    repsRef: 8,
    weight: 60,
    weightRef: 60,
    duration: null,
    durationRef: null,
};
const plankSet: NewActivitySet = {
    ...benchSet,
    exCat: 19,
    exId: 43,
    reps: 0,
    repsRef: null,
    weight: 0,
    weightRef: null,
    duration: 45,
    durationRef: 45,
};
const restSet: NewActivitySet = {
    ...plankSet,
    exCat: null,
    exId: null,
    kind: StepType.Rest,
    duration: 90,
    durationRef: 90,
};
const draft = { name: "Push", workout: 3, sets: [benchSet, plankSet] };

describe("NewActivityUtils", () => {
    it("starts from a draft as if it had just finished", () => {
        const form = NewActivityUtils.form(draft, 45 * 60, NOW, same);
        expect(form.start).toEqual(new Date(2026, 11, 23, 17, 45));
        expect(form.minutes).toBe(45);
        expect(form.workout).toBe(3);
        expect(form.sets.map((s) => s.byTime)).toEqual([false, true]);
        expect(NewActivityUtils.isValid(form, NOW)).toBe(true);
    });

    it("starts from scratch with an empty set, not valid yet", () => {
        const form = NewActivityUtils.form(null, 0, NOW, same);
        expect(form.minutes).toBeNull();
        expect(form.sets).toHaveLength(1);
        expect(NewActivityUtils.isValid(form, NOW)).toBe(false);
    });

    it("sends the sets back as they came", () => {
        const form = NewActivityUtils.form(draft, 45 * 60, NOW, same);
        const activity = NewActivityUtils.toBackend(form, same);
        expect(activity.sets).toEqual(draft.sets);
        expect(activity.duration).toBe(45 * 60);
        expect(activity.notes).toBeNull();
    });

    it("converts the weights to the display unit and back", () => {
        const form = NewActivityUtils.form(draft, 60, NOW, (kg) => kg * 2);
        expect(form.sets[0].weight).toBe(120);
        const { sets } = NewActivityUtils.toBackend(form, (v) => v / 2);
        expect([sets[0].weight, sets[0].weightRef]).toEqual([60, 60]);
    });

    it("sends only the time or the reps and their target, as the set is done", () => {
        const form = NewActivityUtils.form(draft, 60, NOW, same);
        form.sets[0] = { ...form.sets[0], byTime: true, duration: 30 };
        form.sets[1] = { ...form.sets[1], byTime: false, reps: 5 };
        const { sets } = NewActivityUtils.toBackend(form, same);
        expect(sets.map((s) => [s.reps, s.duration])).toEqual([
            [0, 30],
            [5, null],
        ]);
        expect(sets.map((s) => [s.repsRef, s.durationRef])).toEqual([
            [null, null],
            [null, null],
        ]);
        // The form still has them, for when the set is switched back
        expect(form.sets[0].repsRef).toBe(8);
        expect(form.sets[1].durationRef).toBe(45);
    });

    it("duplicates a set right after it with its own key", () => {
        const { sets } = NewActivityUtils.form(draft, 60, NOW, same);
        const copied = NewActivityUtils.duplicate(sets, sets[0].key);
        expect(copied.map((s) => s.exCat)).toEqual([0, 0, 19]);
        expect(new Set(copied.map((s) => s.key)).size).toBe(3);
    });

    it("keeps the rests, out of the count and with just their time", () => {
        const sets = [benchSet, restSet, plankSet];
        const form = NewActivityUtils.form({ ...draft, sets }, 60, NOW, same);
        expect(NewActivityUtils.positions(form.sets)).toEqual([1, null, 2]);
        expect(NewActivityUtils.isValid(form, NOW)).toBe(true);
        expect(NewActivityUtils.toBackend(form, same).sets).toEqual(sets);

        // A set turned into a rest
        form.sets[0] = { ...form.sets[0], kind: StepType.Rest };
        expect(NewActivityUtils.toBackend(form, same).sets[0]).toEqual({
            ...restSet,
            duration: null,
            durationRef: null,
        });
    });

    it("only needs an exercise in the sets of that kind", () => {
        const warmup = { ...restSet, kind: StepType.Warmup, duration: null };
        const form = NewActivityUtils.form(
            { ...draft, sets: [warmup, benchSet] },
            60,
            NOW,
            same,
        );
        expect(NewActivityUtils.isValid(form, NOW)).toBe(true);
        form.sets[0] = { ...form.sets[0], kind: StepType.Exercise };
        expect(NewActivityUtils.isValid(form, NOW)).toBe(false);
    });

    it("drops the targets when the exercise changes", () => {
        const [set] = NewActivityUtils.form(draft, 60, NOW, same).sets;
        expect(NewActivityUtils.withExercise(set, 0, 1)).toBe(set);
        expect(NewActivityUtils.withExercise(set, 0, 2)).toMatchObject({
            exId: 2,
            reps: 8,
            repsRef: null,
            weightRef: null,
        });
    });

    it("rejects future or half typed starts and incomplete sets", () => {
        const form = NewActivityUtils.form(draft, 60, NOW, same);
        const invalid = [
            { start: new Date(NOW.getTime() + 60_000) },
            { start: new Date(NaN) },
            { name: " " },
            { minutes: null },
            { sets: [] },
            { sets: [{ ...form.sets[0], kind: StepType.Rest }] },
            { sets: [{ ...form.sets[0], reps: 0 }] },
            { sets: [{ ...form.sets[0], exId: null }] },
            { sets: [{ ...form.sets[1], duration: 0 }] },
        ];
        for (const changes of invalid) {
            expect(NewActivityUtils.isValid({ ...form, ...changes }, NOW)).toBe(
                false,
            );
        }
    });
});
