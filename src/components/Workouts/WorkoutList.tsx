import { WorkoutDetails, WorkoutListItem } from "@/utils/backend/models";
import { WorkoutModal } from "./modals/WorkoutModal";
import { WorkoutRow } from "./rows/WorkoutRow";
import { BackendClient } from "@/utils/backend/client";
import { useContext, useState } from "react";
import { AppContext } from "@/context/AppContext";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { useBackendList } from "@/hooks/useBackendList";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import "@/styles/Workouts/WorkoutLists.css";
import { WorkoutStepsModal } from "./modals/WorkoutStepsModal";
import { Button } from "@mui/material";
import { WorkoutUtils } from "@/utils/WorkoutUtils";
import { BackendListener } from "@/utils/backend/listener";
import { useFilterList } from "@/hooks/useFilterList";
import { ConfirmDialog } from "@/components/Dialogs/ConfirmDialog";
import { PlanningPanel } from "./PlanningPanel";
import { PlanWorkoutModal } from "./modals/PlanWorkoutModal";
import { ReschedulePlanModal } from "./modals/ReschedulePlanModal";
import { WorkoutPlanListItem } from "@/utils/backend/models";
import { useCurrentDay } from "@/hooks/useCurrentDay";
import { isSameDay, startOfDay } from "date-fns";

export function WorkoutsList() {
    const {
        activitiesVersion,
        connectUser,
        unloadableWorkouts,
        reloadUnloadableWorkouts,
    } = useContext(AppContext);
    const { translate, toKg, formatTimeDate } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();

    const sortWorkouts = (workouts: WorkoutListItem[]): WorkoutListItem[] => {
        return workouts.sort((a, b) => {
            if (a.enabled && !b.enabled) {
                return -1;
            } else if (b.enabled && !a.enabled) {
                return 1;
            } else if (a.name.length > 0 && b.name.length > 0) {
                return a.name.localeCompare(b.name);
            } else {
                if (a.name.length == 0) {
                    return 1;
                } else {
                    return -1;
                }
            }
        });
    };

    const [workouts, setWorkouts, refreshList] =
        useBackendList<WorkoutListItem>(
            () =>
                BackendClient.getWorkoutList().then((data) =>
                    sortWorkouts(data),
                ),
            [activitiesVersion],
        );
    const [workoutDetails, setWorkoutDetails] = useState<
        WorkoutDetails | undefined
    >(undefined);
    const [workoutEdit, setWorkoutEdit] = useState<WorkoutDetails | undefined>(
        undefined,
    );
    const [isEdit, setIsEdit] = useState(false);
    const [planning, setPlanning] = useState(false);
    const [rescheduling, setRescheduling] = useState<
        WorkoutPlanListItem | undefined
    >(undefined);
    const [deleting, setDeleting] = useState<
        { id: number; name: string } | undefined
    >(undefined);
    const [selectedDays, setSelectedDays] = useState(() => [
        startOfDay(new Date()),
    ]);
    // Re-renders at midnight so the past-day check stays current
    const currentDay = useCurrentDay();
    const [plans, , refreshPlans] = useBackendList(
        BackendClient.getPlannedWorkouts,
        [activitiesVersion],
    );

    const hasPastDay = selectedDays.some(
        (day) => day < startOfDay(new Date(currentDay)),
    );
    // A workout can be planned while some selected day lacks it; the days having it are skipped
    const availableWorkouts = workouts.filter(
        (w) =>
            w.enabled &&
            selectedDays.some(
                (day) =>
                    !plans.some(
                        (p) =>
                            p.workout == w.id &&
                            isSameDay(new Date(p.date * 1000), day),
                    ),
            ),
    );
    const workoutsById = new Map(workouts.map((w) => [w.id, w]));
    // Earliest plan from today on not done yet, by workout
    const today = startOfDay(new Date(currentDay)).getTime() / 1000;
    const nextPlans = new Map<number, number>();
    for (const plan of plans) {
        const next = nextPlans.get(plan.workout);
        if (
            plan.activity == null &&
            plan.date >= today &&
            (next === undefined || plan.date < next)
        ) {
            nextPlans.set(plan.workout, plan.date);
        }
    }

    const addPlan = (workout: number) => {
        withLoading(
            BackendClient.addPlannedWorkout(
                selectedDays.map((day) => day.getTime() / 1000),
                workout,
            ),
        ).then(() => {
            setPlanning(false);
            refreshPlans();
        });
    };

    const removePlan = (plan: WorkoutPlanListItem) => {
        withLoading(
            BackendClient.deletePlannedWorkout(plan.date, plan.workout),
        ).then(refreshPlans);
    };

    const reschedulePlan = (plan: WorkoutPlanListItem, day: Date) => {
        withLoading(
            BackendClient.reschedulePlannedWorkout(
                plan.date,
                plan.workout,
                startOfDay(day).getTime() / 1000,
            ),
        ).then(() => {
            setRescheduling(undefined);
            refreshPlans();
        });
    };

    const deleteWorkout = (id: number) => {
        setDeleting(undefined);
        withLoading(BackendClient.deleteWorkout(id)).then(() => {
            setWorkoutDetails(undefined);
            refreshList();
            refreshPlans();
            reloadUnloadableWorkouts();
        });
    };

    const openEdit = (workout: WorkoutDetails | undefined, edit: boolean) => {
        setIsEdit(edit);
        if (edit) {
            setWorkoutEdit(workout);
        } else {
            if (workout === undefined) {
                const workout: WorkoutDetails = {
                    id: 0,
                    name: "",
                    avgTime: 0,
                    avgVolume: 0,
                    enabled: true,
                    progression: true,
                    autoNotes: true,
                    latestActivity: 0,
                    activityCount: 0,
                    activities: [],
                    notes: null,
                    steps: WorkoutUtils.toWorkoutSteps(
                        [structuredClone(WorkoutUtils.DEFAULT_GROUP)],
                        toKg,
                    ),
                    primaryMuscles: [],
                    secondaryMuscles: [],
                    loadingIssues: [],
                };
                setWorkoutEdit(workout);
            } else {
                // A duplicate is a new workout, so it gets an id of its own when saved
                setWorkoutEdit({
                    ...workout,
                    id: 0,
                    name: workout.name + " - 2",
                });
            }
        }
        setWorkoutDetails(undefined);
    };

    const importFromFit = () => {
        withLoading(BackendClient.importWorkouts()).then((count) => {
            if (count > 0) {
                refreshList();
                reloadUnloadableWorkouts();
            }
        });
    };

    useBackendEvent(BackendListener.onAddedWorkoutSteps, (ids) => {
        setWorkouts((prev) =>
            prev.map((w) =>
                ids.includes(w.id) ? { ...w, hasSteps: true } : w,
            ),
        );
    });

    const getWorkoutDetails = (id: number) => {
        withLoading(BackendClient.getWorkoutDetails(id)).then((details) => {
            setWorkoutDetails(details);
        });
    };

    const openEditById = (id: number) => {
        withLoading(BackendClient.getWorkoutDetails(id)).then((workout) =>
            openEdit(workout, true),
        );
    };

    const openDuplicateById = (id: number) => {
        withLoading(BackendClient.getWorkoutDetails(id)).then((workout) => {
            openEdit(workout, false);
        });
    };

    const setWorkoutState = (id: number, status: boolean) => {
        const res = workouts.map((w) => {
            if (w.id == id) {
                return { ...w, enabled: status };
            } else {
                return { ...w };
            }
        });
        setWorkouts(res);
    };

    const [filter, filteredWorkouts] = useFilterList(workouts, (workout) => {
        if (workout.latestActivity !== null) {
            return [workout.name, formatTimeDate(workout.latestActivity)];
        } else {
            return [workout.name];
        }
    });

    const changeEnabled = (workout: number, enabled: boolean) => {
        setWorkouts((prev) =>
            sortWorkouts(
                prev.map((wk) => {
                    if (wk.id == workout) {
                        wk.enabled = enabled;
                    }
                    return wk;
                }),
            ),
        );
    };

    return (
        <>
            <div className="list-header">
                {filter}
                <div className="list-actions">
                    <Button onClick={importFromFit} variant="outlined">
                        {translate("import_from_disk")}
                    </Button>
                    <Button
                        onClick={() => openEdit(undefined, false)}
                        variant="contained"
                    >
                        {translate("create_workout")}
                    </Button>
                </div>
            </div>
            <div className="workouts-layout">
                <div className="list-layer">
                    <table>
                        <thead>
                            <tr>
                                <th>{translate("workout")}</th>
                                <th>{translate("latest_activity")}</th>
                                <th>{translate("next_plan")}</th>
                                <th className="num">
                                    {translate("avg_workload")}
                                </th>
                                <th></th>
                            </tr>
                        </thead>
                        <tbody>
                            {filteredWorkouts.map((workout) => (
                                <WorkoutRow
                                    // Again at midnight, as its dates are relative to today
                                    key={`${workout.id}-${currentDay}`}
                                    workout={workout}
                                    nextPlan={nextPlans.get(workout.id)}
                                    unloadable={unloadableWorkouts.has(
                                        workout.id,
                                    )}
                                    onSelect={getWorkoutDetails}
                                    onOpenEdit={openEditById}
                                    onOpenDuplicate={openDuplicateById}
                                    onDelete={(id, name) =>
                                        setDeleting({ id, name })
                                    }
                                />
                            ))}
                        </tbody>
                    </table>
                </div>
                <PlanningPanel
                    plans={plans}
                    workouts={workoutsById}
                    selectedDays={selectedDays}
                    onSelectDays={setSelectedDays}
                    onRemove={removePlan}
                    onReschedule={setRescheduling}
                    onPlan={() => setPlanning(true)}
                    onExport={() => withLoading(BackendClient.exportPlanning())}
                    canPlan={!hasPastDay && availableWorkouts.length > 0}
                />
            </div>

            <div>
                {workoutDetails && (
                    <WorkoutModal
                        workout={workoutDetails}
                        showEnable={true}
                        onClose={() => setWorkoutDetails(undefined)}
                        onUpdate={setWorkoutState}
                        onOpenEdit={(workout) => openEdit(workout, true)}
                        onDelete={() =>
                            setDeleting({
                                id: workoutDetails.id,
                                name: workoutDetails.name,
                            })
                        }
                        onEnabledChange={(enabled) =>
                            changeEnabled(workoutDetails.id, enabled)
                        }
                    />
                )}
            </div>

            <div>
                {workoutEdit && (
                    <WorkoutStepsModal
                        workout={workoutEdit}
                        isEdit={isEdit}
                        onClose={() => {
                            setWorkoutEdit(undefined);
                            refreshList();
                        }}
                    />
                )}
            </div>

            {deleting && (
                <ConfirmDialog
                    title="delete_workout"
                    message={
                        connectUser
                            ? "confirm_delete_workout_connect"
                            : "confirm_delete_workout"
                    }
                    messageValues={[deleting.name]}
                    confirmLabel="delete"
                    onConfirm={() => deleteWorkout(deleting.id)}
                    onCancel={() => setDeleting(undefined)}
                />
            )}

            {planning && (
                <PlanWorkoutModal
                    days={selectedDays}
                    workouts={availableWorkouts}
                    onAdd={addPlan}
                    onClose={() => setPlanning(false)}
                />
            )}

            {rescheduling && (
                <ReschedulePlanModal
                    plan={rescheduling}
                    plans={plans}
                    workoutName={workoutsById.get(rescheduling.workout)?.name}
                    onReschedule={(day) => reschedulePlan(rescheduling, day)}
                    onClose={() => setRescheduling(undefined)}
                />
            )}
        </>
    );
}
