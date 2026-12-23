import { AppContext } from "@/context/AppContext";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { useCurrentDay } from "@/hooks/useCurrentDay";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { ActivityUtils, WorkoutLoad } from "@/utils/ActivityUtils";
import { recordsBetween } from "@/utils/HeatmapUtils";
import { usePickerAdapter } from "@mui/x-date-pickers/hooks";
import { useContext, useEffect, useEffectEvent, useState } from "react";
import {
    ActivityListItem,
    MuscleSets,
    WorkoutListItem,
    WorkoutStep,
} from "@/utils/backend/models";
import { BackendListener } from "@/utils/backend/listener";

export interface PeriodStats {
    activities: number;
    time: number;
    kcal: number;
    load: number;
    /// Sum of the intensity of the sets with one, in % of the 1RM, and how many they are
    intensitySum: number;
    intensitySets: number;
    /// Sum of the best performance of each exercise of each activity, the 1RM its set estimates in %
    /// of the one of the exercise, and how many exercises they are
    performanceSum: number;
    performanceExercises: number;
    /// Personal records when performed, even if beaten since
    records: number;
}

export interface NextWorkout {
    /// Planned date (local midnight, seconds); undefined when it is just a suggestion
    date?: number;
    details: WorkoutListItem;
    /// Steps of the workout, to estimate its time and weight
    steps: WorkoutStep[];
}

export const PERIODS = ["today", "thisWeek", "previousWeek"] as const;
type Period = (typeof PERIODS)[number];
export type HomeStats = Record<Period, PeriodStats>;

// Calendar weeks the muscle map covers: the current one and the previous ones up to this many
const MUSCLE_MAP_WEEKS = 4;
const WEEK_SECONDS = 7 * 24 * 60 * 60;

/// Calendar weeks of the muscle map period with some strength training counted for the stats, split in
/// 7-day spans from its first day, the start of a week, as the backend splits the weeks a muscle was
/// worked. Activities hidden from
/// the stats are left out, as the backend leaves out their sets
const countStrengthWeeks = (
    activities: ActivityListItem[],
    since: number,
): number =>
    new Set(
        activities
            .filter(
                (a) =>
                    a.timestamp >= since &&
                    !a.hideStats &&
                    ActivityUtils.isStrength(a),
            )
            .map((a) => Math.floor((a.timestamp - since) / WEEK_SECONDS)),
    ).size;

const emptyPeriod = (): PeriodStats => ({
    activities: 0,
    time: 0,
    kcal: 0,
    load: 0,
    intensitySum: 0,
    intensitySets: 0,
    performanceSum: 0,
    performanceExercises: 0,
    records: 0,
});

const emptyStats = (): HomeStats => ({
    today: emptyPeriod(),
    thisWeek: emptyPeriod(),
    previousWeek: emptyPeriod(),
});

const addActivity = (stats: PeriodStats, activity: ActivityListItem) => {
    stats.activities += 1;
    stats.time += activity.timerTime;
    stats.kcal += activity.activeCalories;
    stats.load += activity.trainingLoad;
    stats.intensitySum += activity.intensitySum;
    stats.intensitySets += activity.intensitySets;
    stats.performanceSum += activity.performanceSum;
    stats.performanceExercises += activity.performanceExercises;
};

// Activities must be sorted by timestamp, most recent first
const calculateStats = (
    activities: ActivityListItem[],
    heatMap: [number, number, number, number][][],
    today: number,
    adapter: ReturnType<typeof usePickerAdapter>,
): HomeStats => {
    const stats = emptyStats();

    const startOfWeek = adapter.startOfWeek(adapter.startOfDay(new Date()));
    const thisWeekLimit = startOfWeek.getTime() / 1000;
    const prevWeekLimit = adapter.addWeeks(startOfWeek, -1).getTime() / 1000;

    for (const activity of activities) {
        if (activity.timestamp < prevWeekLimit) {
            break;
        }
        if (activity.timestamp >= thisWeekLimit) {
            addActivity(stats.thisWeek, activity);
            if (activity.timestamp >= today) {
                addActivity(stats.today, activity);
            }
        } else {
            addActivity(stats.previousWeek, activity);
        }
    }

    const now = new Date();
    stats.today.records = recordsBetween(heatMap, now, now);
    stats.thisWeek.records = recordsBetween(heatMap, startOfWeek, now);
    stats.previousWeek.records = recordsBetween(
        heatMap,
        adapter.addWeeks(startOfWeek, -1),
        adapter.addDays(startOfWeek, -1),
    );

    return stats;
};

// Follows a task, with the loading overlay or without it
type TrackTask = <T>(promise: Promise<T>) => Promise<T>;

const quietly: TrackTask = (promise) => promise;

/**
 * Data of the home dashboard: training status, last activity and next workout. Fetched again when
 * activities are added, the locale changes or the day turns, and on `refresh`.
 */
export function useHomeData() {
    const { activitiesVersion } = useContext(AppContext);
    const withLoading = useLoadingTask();
    const adapter = usePickerAdapter();

    const day = useCurrentDay();
    const [workload, setWorkload] = useState<WorkoutLoad[]>([]);
    const [stats, setStats] = useState<HomeStats>(emptyStats);
    const [heatMapData, setHeatMapData] = useState<
        [number, number, number, number][][] | undefined
    >(undefined);
    const [muscleSets, setMuscleSets] = useState<Record<string, MuscleSets>>(
        {},
    );
    const [strengthWeeks, setStrengthWeeks] = useState(0);

    const [workout, setWorkout] = useState<NextWorkout | undefined>(undefined);
    const [rest, setRest] = useState(false);
    const [activity, setLastActivity] = useState<ActivityListItem | undefined>(
        undefined,
    );

    // Shown once its steps are fetched, so the card doesn't change size
    const showWorkout = (
        track: TrackTask,
        details: WorkoutListItem,
        date?: number,
    ) =>
        track(BackendClient.getWorkoutDetails(details.id)).then(({ steps }) =>
            setWorkout({ date, details, steps }),
        );

    const load = (track: TrackTask) => {
        const today =
            new Date(new Date().setHours(0, 0, 0, 0)).getTime() / 1000;
        track(
            BackendClient.getActivities(
                today - ActivityUtils.LOAD_DAYS * 24 * 60 * 60,
            ),
        ).then((activities) => {
            const workout_data = ActivityUtils.calculateWorkoutLoad(activities);
            const overreaching = ActivityUtils.isOverreaching(workout_data);
            const todayLoad = activities
                .filter((a) => a.timestamp >= today)
                .reduce((load, a) => load + a.trainingLoad, 0);

            track(BackendClient.getHeatmapData()).then((heatMap) => {
                setHeatMapData(heatMap);
                setStats(calculateStats(activities, heatMap, today, adapter));
            });
            const muscleSince =
                adapter
                    .addWeeks(
                        adapter.startOfWeek(adapter.startOfDay(new Date())),
                        1 - MUSCLE_MAP_WEEKS,
                    )
                    .getTime() / 1000;
            track(BackendClient.getMuscleSets(muscleSince)).then(setMuscleSets);
            setStrengthWeeks(countStrengthWeeks(activities, muscleSince));

            Promise.all([
                track(BackendClient.getNextPlannedWorkout()),
                track(BackendClient.getWorkoutList()),
            ]).then(([next, workouts]) => {
                const planned =
                    next !== null
                        ? workouts.find((w) => w.id == next.workout)
                        : undefined;

                if (next !== null && planned) {
                    setRest(false);
                    return showWorkout(track, planned, next.date);
                }

                // No planned workout: fall back to the activity suggestion
                setRest(todayLoad > 50 || overreaching);

                const filtered = workouts.filter((w) => w.enabled);
                if (!overreaching && filtered.length > 0) {
                    // Never-done workouts take priority, otherwise the least recent one
                    let oldest = filtered.find((w) => w.latestActivity == null);
                    if (oldest === undefined) {
                        oldest = filtered[0];
                        for (const w of filtered) {
                            if (oldest.latestActivity! > w.latestActivity!) {
                                oldest = w;
                            }
                        }
                    }
                    return showWorkout(track, oldest);
                }
                setWorkout(undefined);
            });

            setWorkload(workout_data);

            // Undefined without activities in the period
            setLastActivity(activities[0]);
        });
    };

    const refresh = () => load(withLoading);

    useBackendEvent(BackendListener.onActivityLocationUpdate, (data) => {
        setLastActivity((prev) =>
            prev && prev.timestamp == data.activity
                ? { ...prev, name: data.location }
                : prev,
        );
    });

    useBackendEvent(BackendListener.onAddedWorkoutSteps, (ids) => {
        if (workout && ids.includes(workout.details.id)) {
            showWorkout(
                quietly,
                { ...workout.details, hasSteps: true },
                workout.date,
            );
        }
    });

    // Once loaded, what triggers it comes from the background (a sync, the assistant)
    const onRefreshTrigger = useEffectEvent(() =>
        load(heatMapData === undefined ? withLoading : quietly),
    );

    useEffect(() => {
        onRefreshTrigger();
    }, [activitiesVersion, adapter, day]);

    return {
        workload,
        stats,
        heatMapData,
        muscleSets,
        strengthWeeks,
        workout,
        rest,
        activity,
        refresh,
    };
}
