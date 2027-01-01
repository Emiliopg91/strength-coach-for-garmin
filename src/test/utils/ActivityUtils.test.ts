import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ActivityUtils, WorkoutLoad } from "@/utils/ActivityUtils";
import {
    BodyCompositionItem,
    ActivityDetails,
    ActivityListItem,
    ActivityStepDto,
    StepType,
} from "@/utils/backend/models";
import { KG_TO_LB } from "@/context/I18nSettingsContext";

const kgToKg = (kg: number) => kg;
const kgToLb = (kg: number) => kg * KG_TO_LB;

/** Degrees expressed in Garmin semicircles. */
const semicircles = (degrees: number) => (degrees * 2 ** 31) / 180;

const makeDetails = (
    overrides: Partial<ActivityDetails> = {},
): ActivityDetails => ({
    activeTime: 0,
    coordinates: [],
    device: null,
    distance: null,
    heartRates: [],
    recordTimes: [],
    hrZones: null,
    laps: [],
    name: "Activity",
    notes: "",
    steps: [],
    speeds: [],
    sport: 0,
    subSport: 0,
    timestamp: 0,
    activeCalories: 0,
    timerTime: 0,
    trainingLoad: 0,
    aerobicEffect: null,
    anaerobicEffect: null,
    bodyBatteryStart: null,
    bodyBatteryEnd: null,
    primaryMuscles: [],
    secondaryMuscles: [],
    connectId: null,
    feeling: null,
    rpe: null,
    hideStats: false,
    hideReport: false,
    ...overrides,
});

const makeSet = (
    overrides: Partial<ActivityStepDto> = {},
): ActivityStepDto => ({
    exCat: 0,
    exId: 0,
    idx: 0,
    pr: false,
    wasPr: false,
    reps: 10,
    repsRef: null,
    kind: StepType.Exercise,
    weight: 50,
    weightRef: null,
    duration: 0,
    durationRef: null,
    intensity: null,
    performance: null,
    startOffset: null,
    ...overrides,
});

describe("ActivityUtils.detailsFromBackend - sets", () => {
    it("keeps rest steps without reps nor weight out of the volume", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                steps: [
                    makeSet({ idx: 0, reps: 10, weight: 50 }),
                    makeSet({
                        idx: 1,
                        exCat: null,
                        exId: null,
                        kind: StepType.Rest,
                        reps: null,
                        weight: null,
                    }),
                ],
            }),
            (kg) => kg,
        );

        expect(details.volume).toBe(500);
        expect(details.steps[1].reps).toBeNull();
        expect(details.steps[1].weight).toBeNull();
    });

    it("averages the intensity of the sets and the best performance of each exercise", () => {
        const averages = (sets: Partial<ActivityStepDto>[]) => {
            const { intensity, performance } = ActivityUtils.detailsFromBackend(
                makeDetails({
                    steps: sets.map((set, idx) => makeSet({ idx, ...set })),
                }),
                kgToKg,
            );
            return { intensity, performance };
        };

        expect(
            averages([
                { intensity: 80, performance: 100 },
                {},
                { intensity: 70, performance: 90 },
                { intensity: 75 },
                { exId: 1, intensity: 70, performance: 80 },
                { exId: 1, intensity: 65, performance: 85 },
            ]),
        ).toEqual({ intensity: 72, performance: 92.5 });
        expect(averages([{}])).toEqual({ intensity: null, performance: null });
    });

    it("sums up the percentages of several activities, the best performance of each exercise once per activity", () => {
        const totals = ActivityUtils.percentageTotals([
            [
                makeSet({ intensity: 80, performance: 100 }),
                makeSet({ intensity: 70, performance: 90 }),
            ],
            [makeSet({ intensity: 60, performance: 80 }), makeSet()],
        ]);

        expect(totals).toEqual({
            intensitySum: 210,
            intensitySets: 3,
            performanceSum: 180,
            performanceExercises: 2,
        });
        expect(ActivityUtils.average(0, 0)).toBeNull();
    });

    it("computes volume across all sets", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                steps: [
                    makeSet({
                        idx: 0,
                        exCat: 1,
                        exId: 2,
                        reps: 10,
                        weight: 60,
                    }),
                    makeSet({
                        idx: 1,
                        exCat: 3,
                        exId: 4,
                        reps: 8,
                        weight: 40,
                    }),
                    makeSet({
                        idx: 2,
                        exCat: 1,
                        exId: 2,
                        reps: 5,
                        weight: 70,
                    }),
                ],
            }),
            kgToKg,
        );

        expect(details.volume).toBe(10 * 60 + 8 * 40 + 5 * 70);
    });

    it("converts weights to the selected unit rounded to one decimal", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({ steps: [makeSet({ reps: 2, weight: 100 })] }),
            kgToLb,
        );

        expect(details.steps[0].weight).toBe(220.5);
        expect(details.volume).toBeCloseTo(441, 6);
    });

    it("rounds kilograms to one decimal", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({ steps: [makeSet({ weight: 62.46 })] }),
            kgToKg,
        );

        expect(details.steps[0].weight).toBe(62.5);
    });

    it("leaves defaults when there are no sets", () => {
        const details = ActivityUtils.detailsFromBackend(makeDetails(), kgToKg);

        expect(details.volume).toBe(0);
    });
});

describe("ActivityUtils.detailsFromBackend - laps", () => {
    it("converts lap start positions from semicircles to degrees", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                laps: [
                    {
                        idx: 0,
                        startLatitude: semicircles(40),
                        startLongitude: semicircles(-3),
                    },
                    { idx: 1, startLatitude: null, startLongitude: null },
                ],
            }),
            kgToKg,
        );

        expect(details.laps[0].startLatitude).toBeCloseTo(40, 10);
        expect(details.laps[0].startLongitude).toBeCloseTo(-3, 10);
        expect(details.laps[1].startLatitude).toBeNull();
        expect(details.laps[1].startLongitude).toBeNull();
    });
});

describe("ActivityUtils.detailsFromBackend - GPS", () => {
    it("finds start/finish points and skips missing coordinates", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                distance: 5,
                coordinates: [
                    null,
                    [semicircles(40), semicircles(-3)],
                    [semicircles(41), semicircles(-3)],
                    [semicircles(42), semicircles(-4)],
                    null,
                ],
            }),
            kgToKg,
        );

        expect(details.start_point[0]).toBeCloseTo(40, 10);
        expect(details.start_point[1]).toBeCloseTo(-3, 10);
        expect(details.finish_point[0]).toBeCloseTo(42, 10);
        expect(details.finish_point[1]).toBeCloseTo(-4, 10);
        expect(details.valid_points).toHaveLength(3);
    });

    it("keeps the distance reported by the device", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                distance: 5,
                coordinates: [
                    [semicircles(0), semicircles(0)],
                    [semicircles(1), semicircles(0)],
                ],
            }),
            kgToKg,
        );

        expect(details.distance).toBe(5);
    });

    it("paints every segment blue when there is no speed data", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                distance: 1,
                coordinates: [
                    [semicircles(0), semicircles(0)],
                    [semicircles(1), semicircles(0)],
                    [semicircles(2), semicircles(0)],
                ],
            }),
            kgToKg,
        );

        expect(details.gps_segments).toHaveLength(2);
        expect(details.gps_segments.map((s) => s.color)).toEqual([
            "hsl(240, 100%, 50%)",
            "hsl(240, 100%, 50%)",
        ]);
        expect(details.gps_segments[1].coordinates[0][0]).toBeCloseTo(1, 10);
        expect(details.gps_segments[1].coordinates[1][0]).toBeCloseTo(2, 10);
    });

    it("colors segments by speed percentile, from blue (slow) to red (fast)", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                distance: 1,
                coordinates: [
                    [semicircles(0), semicircles(0)],
                    [semicircles(1), semicircles(0)],
                    [semicircles(2), semicircles(0)],
                    [semicircles(3), semicircles(0)],
                ],
                speeds: [1, 2, 3],
            }),
            kgToKg,
        );

        expect(details.gps_segments.map((s) => s.color)).toEqual([
            "hsl(200, 100%, 50%)",
            "hsl(120, 100%, 50%)",
            "hsl(40, 100%, 50%)",
        ]);
    });

    it("keeps each speed on its own segment when some samples are stopped or missing", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                distance: 1,
                coordinates: [0, 1, 2, 3, 4, 5].map((lat) => [
                    semicircles(lat),
                    semicircles(0),
                ]),
                speeds: [0, 1, null, 2, 3, 0],
            }),
            kgToKg,
        );

        expect(details.gps_segments.map((s) => s.color)).toEqual([
            "hsl(240, 100%, 50%)",
            "hsl(200, 100%, 50%)",
            "hsl(240, 100%, 50%)",
            "hsl(120, 100%, 50%)",
            "hsl(40, 100%, 50%)",
        ]);
    });
});

describe("ActivityUtils.detailsFromBackend - heart rate", () => {
    it("distributes elapsed time across zones using a 189 bpm floor for max HR", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                timerTime: 100,
                heartRates: [100, 150, 180, null],
            }),
            kgToKg,
        );

        // 100 & missing -> Z1, 150 (79%) -> Z3, 180 (95%) -> Z5
        expect(details.zones_times).toEqual([50, 0, 25, 0, 25]);
    });

    it("uses the observed max HR when it is above 189", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({ timerTime: 20, heartRates: [200, 100] }),
            kgToKg,
        );

        expect(details.zones_times).toEqual([10, 0, 0, 0, 10]);
        expect(details.hrBreathData.map((d) => d.zone)).toEqual([5, 1]);
    });

    it("adjusts the first zone so zones always add up to the elapsed time", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                timerTime: 10,
                heartRates: [100, 120, 150, 160],
            }),
            kgToKg,
        );

        // Each zone rounds 2.5 up to 3, so Z1 absorbs the -2 difference
        expect(details.zones_times).toEqual([1, 3, 3, 3, 0]);
        expect(details.zones_times.reduce((a, b) => a + b, 0)).toBe(10);
    });

    it("uses the zones of the device for their times and the curve", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                timerTime: 100,
                heartRates: [100, 120, 140, 160, 180],
                hrZones: {
                    boundaries: [95, 113, 132, 151, 170, 189],
                    times: [40, 30, 20, 10, 0],
                },
            }),
            kgToKg,
        );

        expect(details.zones_times).toEqual([40, 30, 20, 10, 0]);
        expect(details.hrBreathData.map((d) => d.zone)).toEqual([
            1, 2, 3, 4, 5,
        ]);
    });

    it("computes min/avg/max ignoring missing samples", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                timerTime: 4,
                heartRates: [100, null, 150, 180],
            }),
            kgToKg,
        );

        expect(details.hrRanges).toEqual([100, 143, 180]);
    });

    it.each([
        ["no samples", []],
        ["only missing samples", [null, null, null]],
    ])(
        "keeps HR defaults with %s",
        (_: unknown, heartRates: (number | null)[]) => {
            const details = ActivityUtils.detailsFromBackend(
                makeDetails({ timerTime: 30, heartRates }),
                kgToKg,
            );

            expect(details.zones_times).toEqual([0, 0, 0, 0, 0]);
            expect(details.hrRanges).toEqual([0, 0, 0]);
            expect(details.hrBreathData).toEqual([]);
        },
    );

    it("builds per-sample chart data with its zone", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                timerTime: 5,
                heartRates: [100, 125, 150, 165, 180],
            }),
            kgToKg,
        );

        expect(details.hrBreathData).toEqual([
            { idx: 0, time: 0, pos: 0, hr: 100, avg: 144, zone: 1, set: null },
            { idx: 1, time: 1, pos: 1, hr: 125, avg: 144, zone: 2, set: null },
            { idx: 2, time: 2, pos: 2, hr: 150, avg: 144, zone: 3, set: null },
            { idx: 3, time: 3, pos: 3, hr: 165, avg: 144, zone: 4, set: null },
            { idx: 4, time: 4, pos: 4, hr: 180, avg: 144, zone: 5, set: null },
        ]);
    });

    it("places the samples at their recorded times, in the set going on then", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                timerTime: 60,
                heartRates: [100, 120, 140],
                recordTimes: [0, 5, 40],
                steps: [
                    makeSet({ idx: 0, startOffset: 2 }),
                    makeSet({ idx: 1, startOffset: 30 }),
                    makeSet({ idx: 2, startOffset: null }),
                    makeSet({ idx: 3, startOffset: 40 }),
                ],
            }),
            kgToKg,
        );

        expect(details.hrBreathData.map((d) => d.set)).toEqual([null, 0, 3]);
    });

    it("leaves the pauses out of the chart, but not of the times", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                timerTime: 70,
                heartRates: [100, 110, 120, 130, 140],
                recordTimes: [0, 60, 1000, 1005, 2000],
            }),
            kgToKg,
        );

        expect(details.hrBreathData.map((d) => [d.time, d.pos])).toEqual([
            [0, 0],
            [60, 60],
            [1000, 61],
            [1005, 66],
            [2000, 67],
        ]);
    });

    it("keeps only the recorded samples, without filling the gaps between them", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                timerTime: 10,
                heartRates: [100, 140, null, 150],
                recordTimes: [0, 4, 6, 9],
                steps: [makeSet({ idx: 0, startOffset: 0 })],
            }),
            kgToKg,
        );

        expect(
            details.hrBreathData.map((d) => [d.idx, d.time, d.hr, d.set]),
        ).toEqual([
            [0, 0, 100, 0],
            [1, 4, 140, 0],
            // The one at 6, without heart rate, is left out
            [2, 9, 150, 0],
        ]);
    });

    it("leaves the sets out without times for every sample", () => {
        const details = ActivityUtils.detailsFromBackend(
            makeDetails({
                timerTime: 60,
                heartRates: [100, 120, 140],
                recordTimes: [0, 5],
                steps: [makeSet({ idx: 1, startOffset: 30 })],
            }),
            kgToKg,
        );

        expect(details.hrBreathData.map((d) => d.time)).toEqual([0, 20, 40]);
        expect(details.hrBreathData.map((d) => d.set)).toEqual([
            null,
            null,
            null,
        ]);
    });
});

describe("ActivityUtils.detailsFromBackend - input", () => {
    const backDetails = () =>
        makeDetails({
            steps: [makeSet({ weight: 100 })],
            coordinates: [
                [semicircles(40), semicircles(-3)],
                [semicircles(41), semicircles(-3)],
            ],
            laps: [
                {
                    idx: 0,
                    startLatitude: semicircles(40),
                    startLongitude: semicircles(-3),
                },
            ],
            timerTime: 2,
            heartRates: [120, 150],
        });

    it("does not modify the backend details", () => {
        const back = backDetails();
        const snapshot = structuredClone(back);

        ActivityUtils.detailsFromBackend(back, kgToLb);

        expect(back).toEqual(snapshot);
    });

    it("gives the same result when called twice with the same details", () => {
        const back = backDetails();

        const first = ActivityUtils.detailsFromBackend(back, kgToLb);
        const second = ActivityUtils.detailsFromBackend(back, kgToLb);

        expect(second).toEqual(first);
    });
});

describe("ActivityUtils.isOverreaching", () => {
    const load = (current: number, reference: number): WorkoutLoad => ({
        date: 0,
        upper: 0,
        lower: 0,
        current,
        reference,
    });

    it("is false without data", () => {
        expect(ActivityUtils.isOverreaching([])).toBe(false);
    });

    it("only looks at the last entry", () => {
        expect(
            ActivityUtils.isOverreaching([load(1000, 1), load(100, 100)]),
        ).toBe(false);
        expect(
            ActivityUtils.isOverreaching([load(100, 100), load(151, 100)]),
        ).toBe(true);
    });

    it("starts at the ACWR upper ratio, as Garmin's high load", () => {
        expect(ActivityUtils.isOverreaching([load(149, 100)])).toBe(false);
        expect(ActivityUtils.isOverreaching([load(150, 100)])).toBe(true);
    });
});

describe("ActivityUtils.loadZone", () => {
    it("rates the load against the optimal range, upper edge included as high", () => {
        expect(ActivityUtils.loadZone(79, 80, 150)).toBe("below");
        expect(ActivityUtils.loadZone(80, 80, 150)).toBe("optimal");
        expect(ActivityUtils.loadZone(149, 80, 150)).toBe("optimal");
        expect(ActivityUtils.loadZone(150, 80, 150)).toBe("above");
    });
});

describe("ActivityUtils.loadSegments", () => {
    // `upper` is the height of the band over `lower`, as the chart stacks them
    const point = (date: number, current: number): WorkoutLoad => ({
        date,
        current,
        lower: 80,
        upper: 70,
        reference: 100,
    });

    it("returns nothing for less than two points", () => {
        expect(ActivityUtils.loadSegments([])).toEqual([]);
        expect(ActivityUtils.loadSegments([point(0, 100)])).toEqual([]);
    });

    it("keeps a segment whole when it stays in one zone", () => {
        expect(
            ActivityUtils.loadSegments([point(0, 100), point(10, 120)]),
        ).toEqual([{ x0: 0, y0: 100, x1: 10, y1: 120, zone: "optimal" }]);
    });

    it("splits a segment where it crosses the upper edge", () => {
        expect(
            ActivityUtils.loadSegments([point(0, 130), point(10, 170)]),
        ).toEqual([
            { x0: 0, y0: 130, x1: 5, y1: 150, zone: "optimal" },
            { x0: 5, y0: 150, x1: 10, y1: 170, zone: "above" },
        ]);
    });

    it("splits a segment crossing the whole band into three", () => {
        const zones = ActivityUtils.loadSegments([
            point(0, 60),
            point(10, 160),
        ]).map((s) => [s.x0, s.x1, s.zone]);

        expect(zones).toEqual([
            [0, 2, "below"],
            [2, 9, "optimal"],
            [9, 10, "above"],
        ]);
    });

    it("follows a moving band", () => {
        // The line stays at 100 while the lower edge rises from 80 to 120: crossing at the middle
        const segments = ActivityUtils.loadSegments([
            { date: 0, current: 100, lower: 80, upper: 70, reference: 100 },
            { date: 10, current: 100, lower: 120, upper: 70, reference: 150 },
        ]);

        expect(segments.map((s) => [s.x0, s.x1, s.zone])).toEqual([
            [0, 5, "optimal"],
            [5, 10, "below"],
        ]);
    });
});

describe("ActivityUtils.calculateWorkoutLoad", () => {
    const DAY_MS = 24 * 60 * 60 * 1000;
    const NOW = new Date(2025, 5, 15, 18, 30);
    const TODAY = new Date(2025, 5, 15).getTime();

    const activity = (
        daysAgo: number,
        trainingLoad: number,
    ): ActivityListItem => {
        const date = new Date(NOW);
        date.setDate(date.getDate() - daysAgo);
        return {
            activeCalories: 0,
            bodyBattery: null,
            hasRecord: false,
            hadRecord: false,
            name: "Activity",
            sport: 0,
            subSport: 0,
            timestamp: date.getTime() / 1000,
            timerTime: 0,
            trainingLoad,
            hasSets: false,
            hideStats: false,
            intensitySum: 0,
            intensitySets: 0,
            performanceSum: 0,
            performanceExercises: 0,
        };
    };

    beforeEach(() => {
        vi.useFakeTimers();
        vi.setSystemTime(NOW);
    });

    afterEach(() => {
        vi.useRealTimers();
    });

    it("returns nothing without activities", () => {
        expect(ActivityUtils.calculateWorkoutLoad([])).toEqual([]);
        // Nor with just some without load
        expect(ActivityUtils.calculateWorkoutLoad([activity(0, 0)])).toEqual(
            [],
        );
    });

    it("returns one entry per day for the last chronic window, ending today", () => {
        const result = ActivityUtils.calculateWorkoutLoad([activity(0, 100)]);

        expect(result).toHaveLength(ActivityUtils.CHRONIC_DAYS);
        expect(result[result.length - 1].date).toBe(TODAY);
        for (let i = 1; i < result.length; i++) {
            // Allow for DST shifts
            expect(
                Math.abs(result[i].date - result[i - 1].date - DAY_MS),
            ).toBeLessThanOrEqual(60 * 60 * 1000);
        }
    });

    it("weighs a load spike as Garmin does as days go by", () => {
        const spike = (daysAgo: number) => {
            const result = ActivityUtils.calculateWorkoutLoad([
                activity(daysAgo, 1000),
            ]);
            return result[result.length - 1];
        };

        // Acute: 10, 9, ..., 1 over their sum, per week
        expect(spike(0).current).toBeCloseTo((7000 * 10) / 55, 8);
        expect(spike(9).current).toBeCloseTo(7000 / 55, 8);
        expect(spike(10).current).toBe(0);

        // Chronic: from 0.7 up to 1 at 10 days ago and down to 0 at 35, over their sum
        expect(spike(0).reference).toBeCloseTo((7000 * 0.7) / 21.35, 8);
        expect(spike(10).reference).toBeCloseTo(7000 / 21.35, 8);
        expect(spike(20).reference).toBeCloseTo((7000 * 0.6) / 21.35, 8);

        const { lower, upper, reference } = spike(0);
        expect(lower).toBeCloseTo(reference * 0.8, 8);
        expect(upper).toBeCloseTo(reference * 0.7, 8);
    });

    it("never takes the chronic load below Garmin's minimum", () => {
        const result = ActivityUtils.calculateWorkoutLoad([activity(0, 10)]);

        expect(
            result.every((e) => e.reference === ActivityUtils.MIN_CHRONIC_LOAD),
        ).toBe(true);
    });

    it("sums activities on the same day", () => {
        const single = ActivityUtils.calculateWorkoutLoad([activity(0, 100)]);
        const split = ActivityUtils.calculateWorkoutLoad([
            activity(0, 60),
            activity(0, 40),
        ]);

        expect(split).toEqual(single);
    });

    it("gives the weekly load every day with a constant daily load", () => {
        const activities = Array.from(
            { length: ActivityUtils.LOAD_DAYS },
            (_, i) => activity(i, 80),
        );
        const result = ActivityUtils.calculateWorkoutLoad(activities);

        // The first day too: the days loaded cover its whole chronic window
        for (const day of result) {
            expect(day.current).toBeCloseTo(560, 8);
            expect(day.reference).toBeCloseTo(560, 8);
        }
        expect(ActivityUtils.isOverreaching(result)).toBe(false);
    });

    it("ignores activities older than the days it needs", () => {
        const result = ActivityUtils.calculateWorkoutLoad([
            activity(ActivityUtils.LOAD_DAYS, 5000),
        ]);

        expect(result).toHaveLength(ActivityUtils.CHRONIC_DAYS);
        expect(
            result.every(
                (e) =>
                    e.current === 0 &&
                    e.reference === ActivityUtils.MIN_CHRONIC_LOAD,
            ),
        ).toBe(true);
    });
});

describe("ActivityUtils.maxE1rm", () => {
    it("returns 0 for no sets", () => {
        expect(ActivityUtils.maxE1rm([], false)).toBe(0);
    });

    it("returns the highest estimate across sets", () => {
        const sets = [
            makeSet({ weight: 100, reps: 1 }),
            makeSet({ weight: 90, reps: 5 }),
            makeSet({ weight: 60, reps: 12 }),
        ];

        expect(ActivityUtils.maxE1rm(sets, false)).toBe(
            Math.max(
                ActivityUtils.estimate1rm(100, 1, false),
                ActivityUtils.estimate1rm(90, 5, false),
                ActivityUtils.estimate1rm(60, 12, false),
            ),
        );
        expect(ActivityUtils.maxE1rm(sets, false)).toBe(101);
    });
});

describe("ActivityUtils.repsWeightCurve", () => {
    const WEEK = 7 * 24 * 60 * 60;
    const NOW = 100 * WEEK;
    const activity = (...sets: [number, number][]) => ({
        series: sets.map(([reps, weight]) => makeSet({ reps, weight })),
        weight: null,
    });
    const at = (
        curve: ReturnType<typeof ActivityUtils.repsWeightCurve>,
        reps: number,
    ) => curve.find((p) => p.reps === reps);

    it("draws the whole curve from a single set, through it", () => {
        const curve = ActivityUtils.repsWeightCurve(
            { [`A\n${NOW}`]: activity([8, 68]) },
            false,
        );

        expect(curve.map((p) => p.reps)).toEqual(
            Array.from({ length: 20 }, (_, i) => i + 1),
        );
        expect(at(curve, 1)?.estimate).toBeCloseTo(84.4, 1);
        expect(at(curve, 8)?.estimate).toBeCloseTo(68, 6);
        expect(at(curve, 12)?.estimate).toBeCloseTo(60.3, 1);
        expect(at(curve, 8)?.recent).toEqual({ weight: 68, date: NOW });
        curve.slice(1).forEach((p, i) => {
            expect(p.estimate!).toBeLessThan(curve[i].estimate!);
        });
    });

    it("counts both sides of unilateral exercises", () => {
        const curve = ActivityUtils.repsWeightCurve(
            { [`A\n${NOW}`]: activity([20, 30]) },
            true,
        );

        expect(curve.map((p) => p.reps)).toEqual(
            Array.from({ length: 20 }, (_, i) => i + 1),
        );
        expect(at(curve, 10)?.estimate).toBeCloseTo(30, 6);
        expect(at(curve, 10)?.recent).toEqual({ weight: 30, date: NOW });
        expect(at(curve, 1)?.estimate).toBeCloseTo(40, 6);
    });

    it("groups unilateral sets with odd reps with the reps per side below", () => {
        const curve = ActivityUtils.repsWeightCurve(
            { [`A\n${NOW}`]: activity([17, 30]) },
            true,
        );

        expect(at(curve, 8)?.estimate).toBeCloseTo(30, 6);
        expect(at(curve, 8)?.recent).toEqual({ weight: 30, date: NOW });
    });

    it("stays flat beyond the reps the formula covers, through the best set", () => {
        const curve = ActivityUtils.repsWeightCurve(
            { [`A\n${NOW}`]: activity([35, 86]) },
            false,
        );

        expect(curve.at(-1)).toMatchObject({
            reps: 35,
            recent: { weight: 86, date: NOW },
            previous: null,
        });
        expect(curve.map((p) => p.reps)).toEqual(
            Array.from({ length: 35 }, (_, i) => i + 1),
        );
        expect(at(curve, 35)?.estimate).toBeCloseTo(86, 6);
        expect(at(curve, 30)?.estimate).toBeCloseTo(86, 6);
        expect(at(curve, 20)?.estimate).toBeCloseTo(86, 6);
    });

    it("estimates from the weeks before the last activity, showing older sets only when heavier", () => {
        const old = NOW - 9 * WEEK;
        const curve = ActivityUtils.repsWeightCurve(
            {
                [`A\n${NOW}`]: activity([8, 60], [10, 50]),
                [`A\n${NOW - 8 * WEEK}`]: activity([10, 56]),
                [`A\n${old}`]: activity([8, 80], [10, 40], [12, 50]),
            },
            false,
        );

        expect(at(curve, 10)).toMatchObject({
            recent: { weight: 56, date: NOW - 8 * WEEK },
            previous: null,
        });
        expect(at(curve, 10)?.estimate).toBeCloseTo(56, 6);
        expect(at(curve, 8)).toMatchObject({
            recent: { weight: 60, date: NOW },
            previous: { weight: 80, date: old },
        });
        expect(at(curve, 12)).toMatchObject({
            recent: null,
            previous: { weight: 50, date: old },
        });
    });

    it("is empty without loaded sets", () => {
        expect(ActivityUtils.repsWeightCurve({}, false)).toEqual([]);
        expect(
            ActivityUtils.repsWeightCurve(
                { [`A\n${NOW}`]: activity([10, 0], [0, 50]) },
                false,
            ),
        ).toEqual([]);
    });
});

describe("ActivityUtils.groupByExercises", () => {
    it("skips steps without exercise but keeps warm-ups with one", () => {
        const { exercises } = ActivityUtils.groupByExercises([
            makeSet({ kind: StepType.Warmup, exCat: null, exId: null }),
            makeSet({ kind: StepType.Warmup, exCat: 1, exId: 2 }),
            makeSet({ kind: StepType.Rest, exCat: null, exId: null }),
            makeSet({ exCat: 3, exId: 4 }),
        ]);

        expect(exercises).toEqual(["1-2", "3-4"]);
    });
});

describe("ActivityUtils.exerciseChartData", () => {
    const activities = {
        "Torso\n2000": {
            series: [
                makeSet({ weight: 60, reps: 8 }),
                makeSet({ weight: 50, reps: 12 }),
            ],
            weight: 80,
        },
        "Torso\n1000": {
            series: [makeSet({ weight: 55, reps: 10 })],
            weight: null,
        },
        "Torso\n3000": {
            series: [makeSet({ weight: 70, reps: 6 })],
            weight: 75,
        },
    };

    it("keeps every activity with sets, sorted by date", () => {
        const points = ActivityUtils.exerciseChartData(activities, false);

        expect(points.map((p) => p.date)).toEqual([1000, 2000, 3000]);
    });

    it("takes the heaviest weight, average reps, best e1RM and e1RM relative to bodyweight", () => {
        const point = ActivityUtils.exerciseChartData(activities, false).find(
            (p) => p.date === 2000,
        );

        expect(point).toEqual({
            date: 2000,
            weight: 60,
            reps: 10,
            e1rm: ActivityUtils.maxE1rm(
                activities["Torso\n2000"].series,
                false,
            ),
            relativeWeight:
                ActivityUtils.maxE1rm(activities["Torso\n2000"].series, false) /
                80,
        });
    });

    it("uses null as relative weight when the bodyweight is unknown", () => {
        const [point] = ActivityUtils.exerciseChartData(activities, false);

        expect(point.date).toBe(1000);
        expect(point.relativeWeight).toBeNull();
        expect(point.e1rm).toBe(ActivityUtils.estimate1rm(55, 10, false));
    });

    it("estimates the 1RM per side for unilateral exercises", () => {
        const [point] = ActivityUtils.exerciseChartData(
            {
                "Torso\n1000": {
                    series: [makeSet({ weight: 20, reps: 20 })],
                    weight: null,
                },
            },
            true,
        );

        expect(point.e1rm).toBe(ActivityUtils.estimate1rm(20, 20, true));
        expect(point.e1rm).toBe(ActivityUtils.estimate1rm(20, 10, false));
    });

    it("skips activities without sets", () => {
        expect(
            ActivityUtils.exerciseChartData(
                { "Torso\n1000": { series: [], weight: 80 } },
                false,
            ),
        ).toEqual([]);
    });
});

describe("ActivityUtils.bodyweightAt", () => {
    const metric = (date: number, weight: number): BodyCompositionItem => ({
        date,
        weight,
        fatRatio: 0,
        muscleMass: 0,
        waterRatio: 0,
    });
    const metrics = [metric(2000, 80), metric(1000, 82), metric(3000, 78)];

    it("takes the latest measurement before the date", () => {
        expect(ActivityUtils.bodyweightAt(metrics, 2500)).toBe(80);
        expect(ActivityUtils.bodyweightAt(metrics, 5000)).toBe(78);
    });

    it("ignores a measurement on the same date", () => {
        expect(ActivityUtils.bodyweightAt(metrics, 2000)).toBe(82);
    });

    it("falls back to the latest measurement when none is before", () => {
        expect(ActivityUtils.bodyweightAt(metrics, 500)).toBe(78);
    });

    it("returns null without measurements", () => {
        expect(ActivityUtils.bodyweightAt([], 1000)).toBeNull();
    });
});

describe("ActivityUtils.isStrength", () => {
    it("is true only for the strength training sub-sport", () => {
        expect(ActivityUtils.isStrength({ sport: 10, subSport: 20 })).toBe(
            true,
        );
        // Other training sub-sports, such as cardio
        expect(ActivityUtils.isStrength({ sport: 10, subSport: 26 })).toBe(
            false,
        );
        // Running
        expect(ActivityUtils.isStrength({ sport: 1, subSport: 0 })).toBe(false);
    });
});

describe("ActivityUtils without measured data", () => {
    it("shows a dash instead of the values that weren't measured", () => {
        expect(ActivityUtils.measured(0, String)).toBe("-");
        expect(ActivityUtils.measured(85, String)).toBe("85");
    });

    it("leaves out the active time when it wasn't measured", () => {
        const times = (activeTime: number) =>
            ActivityUtils.times({ activeTime, timerTime: 3600 }, String);
        expect(times(0)).toBe("3600");
        expect(times(1200)).toBe("1200 / 3600");
    });
});

describe("ActivityUtils.formatReps", () => {
    it("shows both sides of unilateral exercises", () => {
        expect(ActivityUtils.formatReps(10, true)).toBe("2x10");
        expect(ActivityUtils.formatReps(10, false)).toBe("10");
    });
});

describe("ActivityUtils.zoneRuns", () => {
    const runsOf = (...zones: number[]) =>
        ActivityUtils.zoneRuns(zones.map((zone) => ({ zone })));

    it("returns no runs without samples", () => {
        expect(runsOf()).toEqual([]);
    });

    it("joins all the samples of a single zone", () => {
        expect(runsOf(5, 5, 5)).toEqual([{ start: 0, end: 3, zone: 5 }]);
    });

    it("starts a run on each zone change, leaving no gaps between them", () => {
        expect(runsOf(5, 5, 1, 5, 2, 2)).toEqual([
            { start: 0, end: 2, zone: 5 },
            { start: 2, end: 3, zone: 1 },
            { start: 3, end: 4, zone: 5 },
            { start: 4, end: 6, zone: 2 },
        ]);
    });
});
