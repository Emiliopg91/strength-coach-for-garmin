import { AppContext } from "@/context/AppContext";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { useCurrentDay } from "@/hooks/useCurrentDay";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { ActivityUtils, WorkoutLoad } from "@/utils/ActivityUtils";
import { usePickerAdapter } from "@mui/x-date-pickers/hooks";
import { useContext, useEffect, useEffectEvent, useState } from "react";
import {
    ActivityListItem,
    MuscleSets,
    WorkoutListItem,
} from "@/utils/backend/models";
import { BackendListener } from "@/utils/backend/listener";

export interface PeriodStats {
    activities: number;
    time: number;
    kcal: number;
    load: number;
}

export interface NextWorkout {
    /// Planned date (local midnight, seconds); undefined when it is just a suggestion
    date?: number;
    details: WorkoutListItem;
}

export const PERIODS = ["today", "thisWeek", "previousWeek"] as const;
type Period = (typeof PERIODS)[number];
export type HomeStats = Record<Period, PeriodStats>;

// Days the muscle map covers: the last 4 weeks, today included
const MUSCLE_MAP_DAYS = 28;

const emptyPeriod = (): PeriodStats => ({
    activities: 0,
    time: 0,
    kcal: 0,
    load: 0,
});

const emptyStats = (): HomeStats => ({
    today: emptyPeriod(),
    thisWeek: emptyPeriod(),
    previousWeek: emptyPeriod(),
});

const addActivity = (stats: PeriodStats, activity: ActivityListItem) => {
    stats.activities += 1;
    stats.time += activity.timer_time;
    stats.kcal += activity.active_calories;
    stats.load += activity.training_load;
};

// Activities must be sorted by timestamp, most recent first
const calculateStats = (
    activities: ActivityListItem[],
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

    return stats;
};

/**
 * Data of the home dashboard: training status, last activity and next workout. Fetched again when
 * activities are added, the locale changes or the day turns, and on `refresh`.
 */
export function useHomeData() {
    const { activitiesVersion } = useContext(AppContext);
    const withLoading = useLoadingTask();
    const adapter = usePickerAdapter();

    const day = useCurrentDay();
    const [availableData, setAvailableData] = useState(false);
    const [workload, setWorkload] = useState<WorkoutLoad[]>([]);
    const [stats, setStats] = useState<HomeStats>(emptyStats);
    const [heatMapData, setHeatMapData] = useState<
        [number, number][][] | undefined
    >(undefined);
    const [muscleSets, setMuscleSets] = useState<Record<string, MuscleSets>>(
        {},
    );

    const [workout, setWorkout] = useState<NextWorkout | undefined>(undefined);
    const [rest, setRest] = useState(false);
    const [activity, setLastActivity] = useState<ActivityListItem | undefined>(
        undefined,
    );

    const refresh = () => {
        const today =
            new Date(new Date().setHours(0, 0, 0, 0)).getTime() / 1000;
        withLoading(
            BackendClient.getActivities(
                today - ActivityUtils.LOAD_DAYS * 24 * 60 * 60,
            ),
        ).then((activities) => {
            setAvailableData(activities.length > 0);

            if (activities.length > 0) {
                const workout_data =
                    ActivityUtils.calculateWorkoutLoad(activities);
                const overreaching = ActivityUtils.isOverreaching(workout_data);
                const newStats = calculateStats(activities, today, adapter);

                withLoading(BackendClient.getHeatmapData()).then(
                    setHeatMapData,
                );
                withLoading(
                    BackendClient.getMuscleSets(
                        today - (MUSCLE_MAP_DAYS - 1) * 24 * 60 * 60,
                    ),
                ).then(setMuscleSets);

                Promise.all([
                    withLoading(BackendClient.getNextPlannedWorkout()),
                    withLoading(BackendClient.getWorkoutList()),
                ]).then(([next, workouts]) => {
                    const planned =
                        next !== null
                            ? workouts.find((w) => w.id == next.workout)
                            : undefined;

                    if (next !== null && planned) {
                        setRest(false);
                        setWorkout({ date: next.date, details: planned });
                        return;
                    }

                    // No planned workout: fall back to the activity suggestion
                    setRest(newStats.today.load > 50 || overreaching);

                    const filtered = workouts.filter((w) => w.enabled);
                    if (!overreaching && filtered.length > 0) {
                        // Never-done workouts take priority, otherwise the least recent one
                        let oldest = filtered.find(
                            (w) => w.latest_activity == null,
                        );
                        if (oldest === undefined) {
                            oldest = filtered[0];
                            for (const w of filtered) {
                                if (
                                    oldest.latest_activity! > w.latest_activity!
                                ) {
                                    oldest = w;
                                }
                            }
                        }
                        setWorkout({ details: oldest });
                    } else {
                        setWorkout(undefined);
                    }
                });

                setStats(newStats);

                setWorkload(workout_data);

                setLastActivity(activities[0]);
            }
        });
    };

    useBackendEvent(BackendListener.onActivityLocationUpdate, (data) => {
        setLastActivity((prev) =>
            prev && prev.timestamp == data.activity
                ? { ...prev, name: data.location }
                : prev,
        );
    });

    useBackendEvent(BackendListener.onAddedWorkoutSteps, (ids) => {
        setWorkout((prev) =>
            prev && ids.includes(prev.details.id)
                ? { ...prev, details: { ...prev.details, has_steps: true } }
                : prev,
        );
    });

    const onRefreshTrigger = useEffectEvent(refresh);

    useEffect(() => {
        onRefreshTrigger();
    }, [activitiesVersion, adapter, day]);

    return {
        availableData,
        workload,
        stats,
        heatMapData,
        muscleSets,
        workout,
        rest,
        activity,
        refresh,
    };
}
