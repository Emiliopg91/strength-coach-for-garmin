import {
    BodyMetricListItem,
    ExerciseActivity,
    ActivityDetails,
    ActivityListItem,
    ActivityStepDto,
} from "./backend/models";
import L from "leaflet";

const SEMICIRCLE_TO_DEGREES = 180.0 / 2 ** 31;

/** Max heart rate assumed for activities without the zones of the device. */
const DEFAULT_MAX_HR = 189;

/** Color of the heart rate curve in each zone. */
const ZONE_COLORS = ["gray", "turquoise", "green", "orange", "red"];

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
        hr: number;
        avg: number;
        color: string;
    }[];
    volume: number;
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
        };

        ActivityUtils.handleSeries(details, fromKg);
        ActivityUtils.handleLaps(details);
        ActivityUtils.handleGpsCoordiates(details);
        ActivityUtils.handleHeartRate(details);

        return details;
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
                if (copy.weight_ref !== null) {
                    copy.weight_ref = Number(
                        fromKg(copy.weight_ref).toFixed(1),
                    );
                }
            });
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
                        details.laps[i].start_latitude &&
                        details.laps[i].start_longitude
                    ) {
                        details.laps[i].start_latitude =
                            details.laps[i].start_latitude! *
                            SEMICIRCLE_TO_DEGREES;
                        details.laps[i].start_longitude =
                            details.laps[i].start_longitude! *
                            SEMICIRCLE_TO_DEGREES;
                    }
                }
            }
        }
    }

    private static handleHeartRate(details: ActivityFrontDetails) {
        // Without any sample (no HR sensor) keep the defaults so the HR section stays hidden
        if (details.heart_rates?.some((hr) => hr)) {
            const validHrs = [];
            for (let i = 0; i < details.heart_rates.length; i++) {
                if (details.heart_rates[i]) {
                    validHrs.push(details.heart_rates[i]!);
                } else {
                    validHrs.push(0);
                }
            }

            // Lower boundary of zones 2 to 5: the device ones, or percentages of the max heart rate
            // for activities imported before they were kept
            const zones = details.hr_zones;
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
                    details.timer_time / details.heart_rates.length;
                let accum = 0;
                details.zones_times.forEach((count, idx) => {
                    const time_i = Math.round(count * timeFraction);
                    details.zones_times[idx] = time_i;
                    accum += time_i;
                });

                details.zones_times[0] +=
                    Math.round(details.timer_time) - accum;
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

                validHrs.forEach((hr, idx) => {
                    const color = ZONE_COLORS[zoneOf(hr)];

                    details.hrBreathData.push({
                        idx: idx,
                        hr,
                        avg: details.hrRanges[1],
                        color,
                    });
                });
            }
        }
    }

    /** Days shown in the load chart. */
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
     */
    public static calculateWorkoutLoad(
        data: ActivityListItem[],
    ): WorkoutLoad[] {
        if (data.length === 0) {
            return [];
        }

        const dailyLoad = new Map<number, number>();
        for (const s of data) {
            const day = startOfDay(new Date(s.timestamp * 1000)).getTime();
            dailyLoad.set(day, (dailyLoad.get(day) ?? 0) + s.training_load);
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

    private static makeMarkerIcon(
        color: string,
        symbol: "play" | "stop",
    ): L.DivIcon {
        return L.divIcon({
            className: "",
            html: `<svg width="25" height="41" viewBox="0 0 25 41" xmlns="http://www.w3.org/2000/svg">
        <path d="M12.5 0C5.6 0 0 5.6 0 12.5c0 9.4 12.5 28.5 12.5 28.5S25 21.9 25 12.5C25 5.6 19.4 0 12.5 0z" fill="${color}" stroke="white" stroke-width="1.5"/>
        <circle cx="12.5" cy="12.5" r="8" fill="white"/>
        ${
            symbol === "play"
                ? `<path d="M10.5 8.5L17.17 12.5L10.5 16.5Z" fill="${color}"/>`
                : `<rect x="8.5" y="8.5" width="8" height="8" fill="${color}"/>`
        }
      </svg>`,
            iconSize: [25, 41],
            iconAnchor: [12, 41],
            popupAnchor: [1, -34],
        });
    }

    public static START_ICON = ActivityUtils.makeMarkerIcon("#249d56", "play");
    public static END_ICON = ActivityUtils.makeMarkerIcon("#e74c3c", "stop");

    public static makeLapIcon(idx: number): L.DivIcon {
        const lapColor = "#2A81CB";
        return L.divIcon({
            className: "",
            html: `<svg width="25" height="41" viewBox="0 0 25 41" xmlns="http://www.w3.org/2000/svg">
          <path d="M12.5 0C5.6 0 0 5.6 0 12.5c0 9.4 12.5 28.5 12.5 28.5S25 21.9 25 12.5C25 5.6 19.4 0 12.5 0z" fill="${lapColor}" stroke="white" stroke-width="1.5"/>
          <circle cx="12.5" cy="12.5" r="8" fill="white"/>
          <text x="12.5" y="12.5" text-anchor="middle" dominant-baseline="central" font-size="10" font-weight="bold" fill="${lapColor}">${idx}</text>
        </svg>`,
            iconSize: [25, 41],
            iconAnchor: [12, 41],
            popupAnchor: [1, -34],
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

    private static exact1rm(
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
        return (100 * weight) / (101.3 - 2.67123 * r);
    }

    /**
     * Weight that can be lifted for each number of reps, estimated from the best 1RM of the weeks
     * before the last activity, along with the heaviest sets performed. Flat beyond the reps the
     * 1RM is estimated from, as those sets count as if they had that many. `activities` is keyed as
     * in `exerciseChartData`. Sorted by reps; empty without loaded sets.
     */
    public static repsWeightCurve(
        activities: Record<string, ExerciseActivity>,
        unilateral: boolean,
    ): RepsWeightPoint[] {
        const sets = Object.entries(activities).flatMap(([key, { series }]) => {
            const date = parseInt(key.split("\n")[1]);
            return series
                .map(({ reps, weight }) => ({
                    date,
                    reps: reps ?? 0,
                    weight: weight ?? 0,
                }))
                .filter(({ reps, weight }) => reps > 0 && weight > 0);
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
                    ActivityUtils.exact1rm(weight, reps, unilateral),
                );
            }
        });
        points.forEach((point) => {
            if ((point.recent?.weight ?? 0) >= (point.previous?.weight ?? 0)) {
                point.previous = null;
            }
        });

        const sides = unilateral ? 2 : 1;
        for (let r = 1; r <= ActivityUtils.MAX_ESTIMATION_REPS; r++) {
            pointAt(r * sides);
        }
        points.forEach((point) => {
            point.estimate =
                oneRm / ActivityUtils.exact1rm(1, point.reps, unilateral);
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
            if (series[i].ex_cat != null) {
                const ex_key = series[i].ex_cat + "-" + series[i].ex_id;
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
