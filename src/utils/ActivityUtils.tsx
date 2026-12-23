import {
    BodyMetricListItem,
    ExerciseActivity,
    ActivityDetails,
    ActivityListItem,
    ActivityStepDto,
} from "./backend/models";

const SEMICIRCLE_TO_DEGREES = 180.0 / 2 ** 31;

/** Max heart rate assumed for activities without the zones of the device. */
const DEFAULT_MAX_HR = 189;

const startOfDay = (d: Date) =>
    new Date(d.getFullYear(), d.getMonth(), d.getDate());

export interface ExerciseChartPoint {
    date: number;
    /** Heaviest weight of the activity, in kg. */
    weight: number;
    /** Average reps per set. */
    reps: number;
    /** Best estimated 1RM of the activity, in kg. */
    e1rm: number;
    /** Estimated 1RM divided by bodyweight; null when the bodyweight is unknown. */
    relativeWeight: number | null;
}

/** Heaviest set performed with some number of reps. */
export interface RepsBestSet {
    /** In kg. */
    weight: number;
    date: number;
}

/** Point of the reps-weight curve; reps count both sides in unilateral exercises. */
export interface RepsWeightPoint {
    reps: number;
    /** Heaviest weight estimated for these reps, in kg. */
    estimate: number;
    /** Best set of the period the estimate is taken from. */
    recent: RepsBestSet | null;
    /** Best set before that period, only when no recent one matches it. */
    previous: RepsBestSet | null;
}

export interface WorkoutLoad {
    date: number;
    upper: number;
    current: number;
    reference: number;
    lower: number;
}

/** Position of the acute load relative to the optimal range. */
export type LoadZone = "above" | "optimal" | "below";

/** Straight piece of the acute load line lying in a single zone, in data coordinates. */
export interface LoadSegment {
    x0: number;
    y0: number;
    x1: number;
    y1: number;
    zone: LoadZone;
}

/** Consecutive samples in the same heart rate zone, from `start` (included) to `end` (excluded). */
export interface ZoneRun {
    start: number;
    end: number;
    zone: number;
}

export interface ActivityFrontDetails extends ActivityDetails {
    zones_times: number[];
    gps_segments: {
        coordinates: [[number, number], [number, number]];
        color: string;
    }[];
    valid_points: [number, number][];
    start_point: [number, number];
    finish_point: [number, number];
    hrRanges: [number, number, number];
    hrBreathData: {
        idx: number;
        /** Seconds since the start of the activity: the recorded one, or spread evenly over the
         * timer time in activities imported before the times were stored. */
        time: number;
        hr: number;
        avg: number;
        /** Heart rate zone, from 1 to 5. */
        zone: number;
        /** Index in `steps` of the set going on at the sample, the last one started by then; null
         * before the first, without the recorded times, which can't be guessed, and in the points
         * filled between two recorded samples. */
        set: number | null;
    }[];
    volume: number;
    /// Average of the sets with one, in % of the 1RM; null without any
    intensity: number | null;
    /// Average of the best performance of each exercise, the 1RM its set estimates in % of the one of
    /// the exercise; null without any. The sets after the best one don't lower it with their fatigue
    performance: number | null;
}

export class ActivityUtils {
    public static detailsFromBackend(
        backDetails: ActivityDetails,
        fromKg: (weight: number) => number,
    ): ActivityFrontDetails {
        // Deep copy: the handlers below convert sets, coordinates and laps in place
        const details: ActivityFrontDetails = {
            ...structuredClone(backDetails),
            zones_times: [0, 0, 0, 0, 0],
            gps_segments: [],
            valid_points: [],
            start_point: [0, 0],
            finish_point: [0, 0],
            hrBreathData: [],
            hrRanges: [0, 0, 0],
            volume: 0,
            intensity: null,
            performance: null,
        };

        ActivityUtils.handleSeries(details, fromKg);
        ActivityUtils.handleLaps(details);
        ActivityUtils.handleGpsCoordiates(details);
        ActivityUtils.handleHeartRate(details);

        return details;
    }

    /**
     * Intensity of the sets of some activities summed, with how many sets have one, and the same of
     * the best performance of each exercise of each activity, as the backend sums them up for the
     * activity list. Each element holds the sets of one activity.
     */
    public static percentageTotals(activities: ActivityStepDto[][]) {
        const totals = {
            intensitySum: 0,
            intensitySets: 0,
            performanceSum: 0,
            performanceExercises: 0,
        };
        for (const steps of activities) {
            const best = new Map<string, number>();
            for (const { exCat, exId, intensity, performance } of steps) {
                if (intensity !== null) {
                    totals.intensitySum += intensity;
                    totals.intensitySets += 1;
                }
                if (performance !== null) {
                    const key = `${exCat}-${exId}`;
                    best.set(key, Math.max(best.get(key) ?? 0, performance));
                }
            }
            for (const performance of best.values()) {
                totals.performanceSum += performance;
                totals.performanceExercises += 1;
            }
        }
        return totals;
    }

    /** `sum` divided by `count`, null when it is 0. */
    public static average(sum: number, count: number): number | null {
        return count > 0 ? sum / count : null;
    }

    private static handleSeries(
        details: ActivityFrontDetails,
        fromKg: (weight: number) => number,
    ) {
        if (details.steps) {
            details.steps.forEach((_, idx) => {
                const copy = { ...details.steps[idx] };
                if (copy.weight !== null) {
                    copy.weight = Number(fromKg(copy.weight).toFixed(1));
                }
                details.steps[idx] = copy;
                details.volume += (copy.reps ?? 0) * (copy.weight ?? 0);
                if (copy.weightRef !== null) {
                    copy.weightRef = Number(fromKg(copy.weightRef).toFixed(1));
                }
            });

            const totals = ActivityUtils.percentageTotals([details.steps]);
            details.intensity = ActivityUtils.average(
                totals.intensitySum,
                totals.intensitySets,
            );
            details.performance = ActivityUtils.average(
                totals.performanceSum,
                totals.performanceExercises,
            );
        }
    }

    private static handleGpsCoordiates(details: ActivityFrontDetails) {
        if (details.coordinates) {
            for (let i = 0; i < details.coordinates.length; i++) {
                if (details.coordinates[i]) {
                    details.start_point = details.coordinates[i]!;
                    break;
                }
            }

            for (let i = details.coordinates.length - 1; i >= 0; i--) {
                if (details.coordinates[i]) {
                    details.finish_point = details.coordinates[i]!;
                    break;
                }
            }

            for (let i = 0; i < details.coordinates.length; i++) {
                if (details.coordinates[i]) {
                    details.coordinates[i]![0] =
                        details.coordinates[i]![0] * SEMICIRCLE_TO_DEGREES;
                    details.coordinates[i]![1] =
                        details.coordinates[i]![1] * SEMICIRCLE_TO_DEGREES;
                    details.valid_points.push(details.coordinates[i]!);
                }
            }

            const colors = [];
            for (let i = 0; i < details.coordinates.length - 1; i++) {
                colors.push(240);
            }
            if (details.speeds && details.speeds.length > 0) {
                // Stopped or missing samples don't count for the percentiles and keep the slowest color
                const sortedSpeeds = details.speeds
                    .filter((speed): speed is number => !!speed)
                    .sort((a, b) => a - b);
                const total = sortedSpeeds.length;

                const lowerBound = (value: number) => {
                    let lo = 0;
                    let hi = sortedSpeeds.length;
                    while (lo < hi) {
                        const mid = (lo + hi) >>> 1;
                        if (sortedSpeeds[mid] < value) {
                            lo = mid + 1;
                        } else {
                            hi = mid;
                        }
                    }
                    return lo;
                };
                const upperBound = (value: number) => {
                    let lo = 0;
                    let hi = sortedSpeeds.length;
                    while (lo < hi) {
                        const mid = (lo + hi) >>> 1;
                        if (sortedSpeeds[mid] <= value) {
                            lo = mid + 1;
                        } else {
                            hi = mid;
                        }
                    }
                    return lo;
                };

                // Speeds and coordinates share their indexes, one per record
                for (
                    let i = 0;
                    i < details.speeds.length && i < colors.length;
                    i++
                ) {
                    const speed = details.speeds[i];
                    if (!speed) {
                        continue;
                    }
                    const countLess = lowerBound(speed);
                    const countEqual = upperBound(speed) - countLess;
                    const percentile = (countLess + countEqual / 2) / total;
                    colors[i] = 240 - Math.round(240 * percentile);
                }
            }

            for (let i = 0; i < details.coordinates.length - 1; i++) {
                if (details.coordinates[i]) {
                    details.gps_segments.push({
                        coordinates: [
                            details.coordinates[i]!,
                            details.coordinates[i + 1]!,
                        ],
                        color: `hsl(${colors[i]}, 100%, 50%)`,
                    });
                }
            }
        }
    }

    private static handleLaps(details: ActivityFrontDetails) {
        if (details.laps.length > 0) {
            if (details.laps.length > 0) {
                for (let i = 0; i < details.laps.length; i++) {
                    if (
                        details.laps[i].startLatitude &&
                        details.laps[i].startLongitude
                    ) {
                        details.laps[i].startLatitude =
                            details.laps[i].startLatitude! *
                            SEMICIRCLE_TO_DEGREES;
                        details.laps[i].startLongitude =
                            details.laps[i].startLongitude! *
                            SEMICIRCLE_TO_DEGREES;
                    }
                }
            }
        }
    }

    private static handleHeartRate(details: ActivityFrontDetails) {
        // Without any sample (no HR sensor) keep the defaults so the HR section stays hidden
        if (details.heartRates?.some((hr) => hr)) {
            const validHrs = [];
            for (let i = 0; i < details.heartRates.length; i++) {
                if (details.heartRates[i]) {
                    validHrs.push(details.heartRates[i]!);
                } else {
                    validHrs.push(0);
                }
            }

            // Lower boundary of zones 2 to 5: the device ones, or percentages of the max heart rate
            // for activities imported before they were kept
            const zones = details.hrZones;
            const maxHr = Math.max(DEFAULT_MAX_HR, ...validHrs);
            const lowerBounds = zones
                ? zones.boundaries.slice(1, 5)
                : [0.6, 0.7, 0.8, 0.9].map((rate) => rate * maxHr);
            const zoneOf = (hr: number) =>
                lowerBounds.filter((bound) => hr >= bound).length;

            if (zones) {
                details.zones_times = [...zones.times];
            } else {
                details.zones_times = [0, 0, 0, 0, 0];
                validHrs.forEach((hr) => {
                    details.zones_times[zoneOf(hr)]++;
                });

                const timeFraction =
                    details.timerTime / details.heartRates.length;
                let accum = 0;
                details.zones_times.forEach((count, idx) => {
                    const time_i = Math.round(count * timeFraction);
                    details.zones_times[idx] = time_i;
                    accum += time_i;
                });

                details.zones_times[0] += Math.round(details.timerTime) - accum;
            }

            if (validHrs.length > 0) {
                const nonZeroHrs = validHrs.filter((valor) => valor !== 0);

                details.hrRanges = [
                    Math.min(...nonZeroHrs),
                    Math.round(
                        nonZeroHrs.reduce((acc, valor) => acc + valor, 0) /
                            nonZeroHrs.length,
                    ),
                    Math.max(...nonZeroHrs),
                ];

                // Only times matching the samples one to one
                const recorded = details.recordTimes.length === validHrs.length;
                const timeOf = (idx: number) =>
                    recorded
                        ? details.recordTimes[idx]
                        : (idx * details.timerTime) / validHrs.length;

                // Sets by start: the samples come in time order, so each looks up from the last one
                const starts = recorded
                    ? details.steps
                          .map((step, set) => ({
                              set,
                              start: step.startOffset,
                          }))
                          .filter(
                              (s): s is { set: number; start: number } =>
                                  s.start !== null,
                          )
                          .sort((a, b) => a.start - b.start)
                    : [];
                let next = 0;

                const push = (time: number, hr: number, set: number | null) =>
                    details.hrBreathData.push({
                        idx: details.hrBreathData.length,
                        time,
                        hr,
                        avg: details.hrRanges[1],
                        zone: zoneOf(hr) + 1,
                        set,
                    });

                validHrs.forEach((hr, idx) => {
                    const time = timeOf(idx);
                    // The recorded samples come at an irregular pace: the gaps between two valid
                    // ones are filled every second along the line joining them, with no set, as
                    // none was recorded there
                    const prev = details.hrBreathData.at(-1);
                    if (recorded && prev && prev.hr > 0 && hr > 0) {
                        for (let t = prev.time + 1; t < time; t++) {
                            const fraction =
                                (t - prev.time) / (time - prev.time);
                            push(
                                t,
                                Math.round(prev.hr + (hr - prev.hr) * fraction),
                                null,
                            );
                        }
                    }
                    while (next < starts.length && starts[next].start <= time) {
                        next++;
                    }
                    push(time, hr, next > 0 ? starts[next - 1].set : null);
                });
            }
        }
    }

    /** Groups the consecutive samples in the same heart rate zone. */
    public static zoneRuns(samples: { zone: number }[]): ZoneRun[] {
        const runs: ZoneRun[] = [];
        samples.forEach(({ zone }, idx) => {
            const last = runs.at(-1);
            if (last?.zone === zone) {
                last.end = idx + 1;
            } else {
                runs.push({ start: idx, end: idx + 1, zone });
            }
        });
        return runs;
    }

    /** Days shown in the load chart. */
    /** FIT sport and sub-sport of strength training, as the report filters them in the backend. */
    public static STRENGTH_SPORT = 10;
    public static STRENGTH_SUB_SPORT = 20;

    /** Load or calories of an activity, "-" for the 0 of those registered by hand, not measured. */
    public static measured(
        value: number,
        format: (value: number) => string,
    ): string {
        return value > 0 ? format(value) : "-";
    }

    /** Active and total time of an activity, just the total when the active one wasn't measured. */
    public static times(
        activity: { activeTime: number; timerTime: number },
        formatDuration: (seconds: number) => string,
    ): string {
        return (
            (activity.activeTime > 0
                ? formatDuration(activity.activeTime) + " / "
                : "") + formatDuration(activity.timerTime)
        );
    }

    /** Whether the activity is a strength training session. */
    public static isStrength(activity: {
        sport: number;
        subSport: number;
    }): boolean {
        return (
            activity.sport == ActivityUtils.STRENGTH_SPORT &&
            activity.subSport == ActivityUtils.STRENGTH_SUB_SPORT
        );
    }

    public static CHRONIC_DAYS = 28;
    /** Days the acute load looks back, today included. */
    private static ACUTE_WINDOW = 10;
    /** Days the chronic load looks back, today included. */
    private static CHRONIC_WINDOW = 35;
    /** Days of activities the load chart needs: its first day looks back a whole chronic window. */
    public static LOAD_DAYS =
        ActivityUtils.CHRONIC_DAYS + ActivityUtils.CHRONIC_WINDOW - 1;
    /** Garmin never takes the chronic load below this. */
    public static MIN_CHRONIC_LOAD = 100;
    /** Acute/chronic ratio from which Garmin rates the load as high. */
    public static ACWR_UPPER_RATIO = 1.5;
    /** Acute/chronic ratio below which Garmin rates the load as low. */
    public static ACWR_LOWER_RATIO = 0.8;

    public static isOverreaching(load: WorkoutLoad[]): boolean {
        if (load.length === 0) {
            return false;
        }
        const last = load[load.length - 1];
        return last.current >= last.reference * ActivityUtils.ACWR_UPPER_RATIO;
    }

    /** Zone of `current` given the optimal range `[lower, upper)`, as Garmin rates it. */
    public static loadZone(
        current: number,
        lower: number,
        upper: number,
    ): LoadZone {
        if (current >= upper) {
            return "above";
        }
        return current < lower ? "below" : "optimal";
    }

    /**
     * Splits the straight acute load line wherever it crosses the edges of the (also straight)
     * optimal range, so each segment lies in a single zone.
     */
    public static loadSegments(load: WorkoutLoad[]): LoadSegment[] {
        const segments: LoadSegment[] = [];
        for (let i = 1; i < load.length; i++) {
            const a = load[i - 1];
            const b = load[i];
            const at = (t: number) => ({
                x: a.date + (b.date - a.date) * t,
                current: a.current + (b.current - a.current) * t,
                lower: a.lower + (b.lower - a.lower) * t,
                upper:
                    a.lower +
                    a.upper +
                    (b.lower + b.upper - a.lower - a.upper) * t,
            });

            // Fractions of the segment where `current - edge` changes sign
            const cuts = [0, 1];
            for (const edge of ["lower", "upper"] as const) {
                const d0 = a.current - at(0)[edge];
                const d1 = b.current - at(1)[edge];
                if (d0 * d1 < 0) {
                    cuts.push(d0 / (d0 - d1));
                }
            }
            cuts.sort((x, y) => x - y);

            for (let j = 1; j < cuts.length; j++) {
                const start = at(cuts[j - 1]);
                const end = at(cuts[j]);
                const mid = at((cuts[j - 1] + cuts[j]) / 2);
                segments.push({
                    x0: start.x,
                    y0: start.current,
                    x1: end.x,
                    y1: end.current,
                    zone: ActivityUtils.loadZone(
                        mid.current,
                        mid.lower,
                        mid.upper,
                    ),
                });
            }
        }
        return segments;
    }

    /** Scales `weights` to add up to 7, so the weighted sum of daily loads is a load per week. */
    private static weeklyWeights(weights: number[]): number[] {
        const total = weights.reduce((sum, w) => sum + w, 0);
        return weights.map((w) => (w * 7) / total);
    }

    /** Weight of the load of each day in the acute load, today first: 10, 9, ..., 1. */
    private static ACUTE_WEIGHTS = ActivityUtils.weeklyWeights(
        Array.from(
            { length: ActivityUtils.ACUTE_WINDOW },
            (_, daysAgo) => ActivityUtils.ACUTE_WINDOW - daysAgo,
        ),
    );

    /**
     * Weight of the load of each day in the chronic load, today first: rises linearly from 0.7 to 1
     * at 10 days ago, then falls linearly to 0 at 35 days ago.
     */
    private static CHRONIC_WEIGHTS = ActivityUtils.weeklyWeights(
        Array.from({ length: ActivityUtils.CHRONIC_WINDOW }, (_, daysAgo) =>
            daysAgo <= 10 ? 0.7 + 0.03 * daysAgo : (35 - daysAgo) / 25,
        ),
    );

    /**
     * Daily acute and chronic load, as Garmin computes them (fitted against Garmin Connect data,
     * which they match once rounded):
     * - acute: weighted sum of the daily loads of the last 10 days,
     * - chronic: weighted sum of the daily loads of the last 35 days, at least 100,
     * - optimal range: between 0.8 and 1.5 times the chronic load.
     *
     * The activities without load, registered by hand, don't count: empty if there are no others.
     */
    public static calculateWorkoutLoad(
        activities: ActivityListItem[],
    ): WorkoutLoad[] {
        const data = activities.filter((a) => a.trainingLoad > 0);
        if (data.length === 0) {
            return [];
        }

        const dailyLoad = new Map<number, number>();
        for (const s of data) {
            const day = startOfDay(new Date(s.timestamp * 1000)).getTime();
            dailyLoad.set(day, (dailyLoad.get(day) ?? 0) + s.trainingLoad);
        }

        const today = startOfDay(new Date());
        const daysBefore = (date: Date, days: number) => {
            const day = new Date(date);
            day.setDate(day.getDate() - days);
            return day;
        };
        const weightedLoad = (date: Date, weights: number[]) =>
            weights.reduce(
                (sum, weight, daysAgo) =>
                    sum +
                    weight *
                        (dailyLoad.get(daysBefore(date, daysAgo).getTime()) ??
                            0),
                0,
            );

        return Array.from({ length: ActivityUtils.CHRONIC_DAYS }, (_, idx) => {
            const day = daysBefore(today, ActivityUtils.CHRONIC_DAYS - 1 - idx);
            const chronic = Math.max(
                weightedLoad(day, ActivityUtils.CHRONIC_WEIGHTS),
                ActivityUtils.MIN_CHRONIC_LOAD,
            );
            return {
                date: day.getTime(),
                lower: chronic * ActivityUtils.ACWR_LOWER_RATIO,
                upper:
                    chronic *
                    (ActivityUtils.ACWR_UPPER_RATIO -
                        ActivityUtils.ACWR_LOWER_RATIO),
                current: weightedLoad(day, ActivityUtils.ACUTE_WEIGHTS),
                reference: chronic,
            };
        });
    }

    private static MAX_ESTIMATION_REPS = 20;

    /** Seconds of sets the reps-weight curve is estimated from, as `ONE_RM_WINDOW_WEEKS`. */
    private static REPS_CURVE_WINDOW = 8 * 7 * 24 * 60 * 60;

    public static estimate1rm(
        weight: number,
        reps: number,
        unilateral: boolean,
    ): number {
        return Math.trunc(ActivityUtils.exact1rm(weight, reps, unilateral));
    }

    public static exact1rm(
        weight: number,
        reps: number,
        unilateral: boolean,
    ): number {
        if (unilateral) {
            reps = Math.floor(reps / 2);
        }

        if (reps <= 1) {
            return weight;
        }

        const r = Math.min(reps, ActivityUtils.MAX_ESTIMATION_REPS);

        if (r <= 10) {
            return (weight * 36) / (37 - r);
        }
        return weight * (1 + r / 30);
    }

    /** Reps per side shown as both sides, as `2x10`, in unilateral exercises. */
    public static formatReps(reps: number, unilateral: boolean): string {
        return unilateral ? `2x${reps}` : `${reps}`;
    }

    /**
     * Weight that can be lifted for each number of reps, estimated from the best 1RM of the weeks
     * before the last activity, along with the heaviest sets performed. Flat beyond the reps the
     * 1RM is estimated from, as those sets count as if they had that many. `activities` is keyed as
     * in `exerciseChartData`. Reps are per side in unilateral exercises.
     * Sorted by reps; empty without loaded sets.
     */
    public static repsWeightCurve(
        activities: Record<string, ExerciseActivity>,
        unilateral: boolean,
    ): RepsWeightPoint[] {
        // Reps per side in unilateral exercises, as the 1RM is estimated from
        const sides = unilateral ? 2 : 1;
        const sets = Object.entries(activities).flatMap(([key, { series }]) => {
            const date = parseInt(key.split("\n")[1]);
            return series
                .filter(
                    ({ reps, weight }) => (reps ?? 0) > 0 && (weight ?? 0) > 0,
                )
                .map(({ reps, weight }) => ({
                    date,
                    reps: Math.max(1, Math.floor(reps! / sides)),
                    weight: weight!,
                }));
        });
        if (sets.length === 0) {
            return [];
        }

        const since =
            sets.reduce((last, { date }) => Math.max(last, date), 0) -
            ActivityUtils.REPS_CURVE_WINDOW;
        const points = new Map<number, RepsWeightPoint>();
        const pointAt = (reps: number) => {
            let point = points.get(reps);
            if (!point) {
                point = { reps, estimate: 0, recent: null, previous: null };
                points.set(reps, point);
            }
            return point;
        };

        let oneRm = 0;
        sets.forEach(({ date, reps, weight }) => {
            const point = pointAt(reps);
            const period = date >= since ? "recent" : "previous";
            if (weight > (point[period]?.weight ?? 0)) {
                point[period] = { weight, date };
            }
            if (period === "recent") {
                oneRm = Math.max(
                    oneRm,
                    ActivityUtils.exact1rm(weight, reps, false),
                );
            }
        });
        points.forEach((point) => {
            if ((point.recent?.weight ?? 0) >= (point.previous?.weight ?? 0)) {
                point.previous = null;
            }
        });

        // Every rep count up to the longest set too, so the flat stretch has a value on each tick
        const lastReps = sets.reduce(
            (last, { reps }) => Math.max(last, reps),
            ActivityUtils.MAX_ESTIMATION_REPS,
        );
        for (let r = 1; r <= lastReps; r++) {
            pointAt(r);
        }
        points.forEach((point) => {
            point.estimate =
                oneRm / ActivityUtils.exact1rm(1, point.reps, false);
        });

        return [...points.values()].sort((a, b) => a.reps - b.reps);
    }

    public static maxE1rm(
        sets: ActivityStepDto[],
        unilateral: boolean,
    ): number {
        return sets.reduce(
            (max, s) =>
                Math.max(
                    max,
                    ActivityUtils.estimate1rm(
                        s.weight ?? 0,
                        s.reps ?? 0,
                        unilateral,
                    ),
                ),
            0,
        );
    }

    /**
     * Bodyweight (kg) at `date`: the latest measurement before it, or the latest overall when
     * there is none before; null without measurements.
     */
    public static bodyweightAt(
        metrics: BodyMetricListItem[],
        date: number,
    ): number | null {
        let before: BodyMetricListItem | null = null;
        let latest: BodyMetricListItem | null = null;
        for (const m of metrics) {
            if (latest === null || m.date > latest.date) {
                latest = m;
            }
            if (m.date < date && (before === null || m.date > before.date)) {
                before = m;
            }
        }
        return (before ?? latest)?.weight ?? null;
    }

    /**
     * One point per activity for the exercise chart: heaviest weight, average reps, best estimated
     * 1RM and that 1RM relative to bodyweight (null when unknown). `activities` is keyed by
     * `"<workout>\n<activity date>"`; activities without sets are skipped. Points are sorted by
     * date.
     */
    public static exerciseChartData(
        activities: Record<string, ExerciseActivity>,
        unilateral: boolean,
    ): ExerciseChartPoint[] {
        const points: ExerciseChartPoint[] = [];

        Object.entries(activities).forEach(([key, activity]) => {
            const date = parseInt(key.split("\n")[1]);
            if (activity.series.length === 0) {
                return;
            }

            let reps = 0;
            let weight = 0;
            activity.series.forEach((s) => {
                reps += s.reps ?? 0;
                weight = Math.max(weight, s.weight ?? 0);
            });
            const e1rm = ActivityUtils.maxE1rm(activity.series, unilateral);
            points.push({
                date,
                weight,
                reps: Math.floor(reps / activity.series.length),
                e1rm,
                relativeWeight:
                    activity.weight !== null ? e1rm / activity.weight : null,
            });
        });

        return points.sort((a, b) => a.date - b.date);
    }

    public static groupByExercises(series: ActivityStepDto[]): {
        exercises: string[];
        groupedSeries: Record<string, [number, ActivityStepDto][]>;
    } {
        const exercises: string[] = [];
        const groupedSeries: Record<string, [number, ActivityStepDto][]> = {};

        let idx = 0;
        for (let i = 0; i < series.length; i++) {
            if (series[i].exCat != null) {
                const ex_key = series[i].exCat + "-" + series[i].exId;
                if (!exercises.includes(ex_key)) {
                    exercises.push(ex_key);
                }

                if (groupedSeries[ex_key] === undefined) {
                    groupedSeries[ex_key] = [];
                }

                groupedSeries[ex_key].push([idx, series[i]]);
            }
            idx++;
        }

        return {
            exercises,
            groupedSeries,
        };
    }
}
