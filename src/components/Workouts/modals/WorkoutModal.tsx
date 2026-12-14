import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ExerciseListItem, WorkoutDetails } from "@/utils/backend/models";
import { useContext, useState } from "react";
import {
    Accordion,
    AccordionDetails,
    AccordionSummary,
    Switch,
} from "@mui/material";
import ExpandMoreIcon from "@mui/icons-material/ExpandMore";
import { BackendClient } from "@/utils/backend/client";
import { AppContext } from "@/context/AppContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { WorkoutVolumeChart } from "../charts/WorkoutVolumeChart";
import { WorkoutActionsMenu } from "../menus/WorkoutActionsMenu";
import { BackendListener } from "@/utils/backend/listener";
import { ExercisesMuscleModel } from "../../Exercises/charts/ExercisesMuscleModel";
import { LoadingIssues } from "../views/LoadingIssues";
import { WorkoutStructure } from "../views/WorkoutStructure";
import { Modal } from "@/components/Dialogs/Modal";
import { WorkoutUtils } from "@/utils/WorkoutUtils";

type Props = {
    workout: WorkoutDetails;
    showEnable: boolean;
    onClose: () => void;
    onEnabledChange?: (suggest: boolean) => void;
    onUpdate?: (id: number, status: boolean) => void;
    onOpenEdit: (workout: WorkoutDetails) => void;
    onOpenDuplicate?: (workout: WorkoutDetails) => void;
};

export function WorkoutModal({
    workout: initialWorkout,
    showEnable,
    onClose,
    onUpdate,
    onOpenEdit,
    onOpenDuplicate,
    onEnabledChange: onSuggestChange = undefined,
}: Props) {
    const withLoading = useLoadingTask();
    const {
        translate,
        fromKg,
        getWeightUnit,
        formatDuration,
        formatTimeDate,
        formatNumber,
        formatPercent,
    } = useContext(I18nSettingsContext);
    const { exercisesCatalog } = useContext(AppContext);
    const [workout, setWorkout] = useState(initialWorkout);
    const [enabled, setEnabled] = useState(initialWorkout.enabled);
    // Needed by the structure for unilateral reps and inherited notes, loaded on first expand
    const [exercises, setExercises] = useState<ExerciseListItem[]>();
    // Reset to the new prop during render instead of in an effect
    const [prevInitialWorkout, setPrevInitialWorkout] =
        useState(initialWorkout);
    if (prevInitialWorkout !== initialWorkout) {
        setPrevInitialWorkout(initialWorkout);
        setWorkout(initialWorkout);
    }

    const reload = () => {
        withLoading(BackendClient.getWorkoutDetails(initialWorkout.id)).then(
            setWorkout,
        );
    };

    useBackendEvent(BackendListener.onAddedWorkoutSteps, (ids) => {
        if (ids.includes(initialWorkout.id)) {
            reload();
        }
    });

    const toggleEnabled = () => {
        withLoading(BackendClient.setWorkoutStatus(workout.id, !enabled)).then(
            () => {
                if (onUpdate) {
                    onUpdate(workout.id, !enabled);
                }
                onSuggestChange!(!enabled);
                setEnabled((prev) => !prev);
            },
        );
    };

    const toggleProgression = () => {
        const progression = !workout.progression;
        withLoading(
            BackendClient.setWorkoutProgression(workout.id, progression),
        ).then(() => {
            // Kept on the workout so a later edit saves the current value
            setWorkout((prev) => ({ ...prev, progression }));
        });
    };

    const onStructureToggle = (_: React.SyntheticEvent, expanded: boolean) => {
        if (expanded && !exercises) {
            withLoading(BackendClient.getExercises()).then(setExercises);
        }
    };

    const steps = WorkoutUtils.parseWorkoutSteps(workout.steps, fromKg);

    // Corrected with how much the sessions already done deviated from their estimate
    const estimatedTime =
        WorkoutUtils.calculateTime(steps, exercisesCatalog) *
        (1 + WorkoutUtils.timeDeviation(workout.activities));

    const showVolume = workout.avgVolume > 0;
    const showReps = workout.activities.some((a) => a.reps > 0);

    return (
        <Modal
            size="md"
            onClose={onClose}
            header={
                <span>
                    {workout.name.length > 0
                        ? workout.name
                        : translate("other")}
                </span>
            }
            actions={
                workout.name.length > 0 && workout.steps.length > 0 ? (
                    <WorkoutActionsMenu
                        workoutId={workout.id}
                        onOpenEdit={() => onOpenEdit(workout)}
                        onOpenDuplicate={
                            onOpenDuplicate && (() => onOpenDuplicate(workout))
                        }
                        onNotesRecalculated={reload}
                        send={workout.enabled}
                    />
                ) : undefined
            }
            body={
                <>
                    <div style={{ display: "flex" }}>
                        <div style={{ flex: 1 }}>
                            <div className="activity-details-row">
                                <table id="workout-details-table">
                                    <colgroup>
                                        <col className="col-200" />
                                        <col className="col-150" />
                                        <col />
                                    </colgroup>
                                    <tbody>
                                        {workout.activityCount > 0 && (
                                            <>
                                                <tr>
                                                    <td>
                                                        {translate(
                                                            "activities",
                                                        )}
                                                        :
                                                    </td>
                                                    <td>
                                                        {formatNumber(
                                                            workout.activityCount,
                                                            0,
                                                        )}
                                                    </td>
                                                </tr>
                                                <tr>
                                                    <td>
                                                        {translate(
                                                            "latest_activity",
                                                        )}
                                                    </td>
                                                    <td>
                                                        {workout.latestActivity &&
                                                            formatTimeDate(
                                                                workout.latestActivity,
                                                            )}
                                                    </td>
                                                </tr>
                                            </>
                                        )}
                                        <tr>
                                            <td>
                                                {translate("estimated_time")}
                                            </td>
                                            <td>
                                                {formatDuration(estimatedTime)}
                                            </td>
                                        </tr>
                                        {workout.activityCount > 0 && (
                                            <tr>
                                                <td>
                                                    {translate("average_time")}
                                                </td>
                                                <td>
                                                    {formatDuration(
                                                        workout.avgTime,
                                                    )}
                                                </td>
                                            </tr>
                                        )}
                                        <tr>
                                            <td>
                                                {translate("estimated_weight")}
                                            </td>
                                            <td>
                                                {formatNumber(
                                                    WorkoutUtils.calculateWeight(
                                                        steps,
                                                    ),
                                                    1,
                                                ) +
                                                    " " +
                                                    getWeightUnit()}
                                            </td>
                                        </tr>
                                        {workout.activityCount > 0 && (
                                            <>
                                                {workout.name.length > 0 && (
                                                    <tr>
                                                        <td>
                                                            {translate(
                                                                "average_volume",
                                                            )}
                                                        </td>
                                                        <td>
                                                            {formatNumber(
                                                                fromKg(
                                                                    workout.avgVolume,
                                                                ),
                                                                1,
                                                            )}{" "}
                                                            {getWeightUnit()}
                                                        </td>
                                                    </tr>
                                                )}
                                            </>
                                        )}
                                        {showEnable && (
                                            <tr>
                                                <td>{translate("enabled")}:</td>
                                                <td>
                                                    <Switch
                                                        checked={enabled}
                                                        onChange={toggleEnabled}
                                                        slotProps={{
                                                            input: {
                                                                "aria-label":
                                                                    translate(
                                                                        "enabled",
                                                                    ),
                                                            },
                                                        }}
                                                    />
                                                </td>
                                            </tr>
                                        )}
                                        {showEnable && (
                                            <tr>
                                                <td>
                                                    {translate("progression")}:
                                                </td>
                                                <td>
                                                    <Switch
                                                        checked={
                                                            workout.progression
                                                        }
                                                        onChange={
                                                            toggleProgression
                                                        }
                                                        slotProps={{
                                                            input: {
                                                                "aria-label":
                                                                    translate(
                                                                        "progression",
                                                                    ),
                                                            },
                                                        }}
                                                    />
                                                </td>
                                            </tr>
                                        )}
                                    </tbody>
                                </table>
                                {(workout.primaryMuscles.length > 0 ||
                                    workout.secondaryMuscles.length > 0) && (
                                    <div className="activity-muscle-model">
                                        <ExercisesMuscleModel
                                            exercises={WorkoutUtils.stepExercises(
                                                steps,
                                            )}
                                        />
                                    </div>
                                )}
                            </div>
                        </div>
                    </div>
                    <LoadingIssues issues={workout.loadingIssues} />
                    {workout.steps.length > 0 && (
                        <Accordion
                            disableGutters
                            onChange={onStructureToggle}
                            slotProps={{ transition: { unmountOnExit: true } }}
                            sx={{
                                backgroundColor: "transparent",
                                backgroundImage: "none",
                                boxShadow: "none",
                                border: "1px solid #e4e4e450",
                                borderRadius: "4px",
                                overflow: "hidden",
                                "&::before": { display: "none" },
                            }}
                        >
                            <AccordionSummary
                                expandIcon={<ExpandMoreIcon />}
                                sx={{
                                    backgroundColor: "#ffffff0d",
                                    "&:hover": { backgroundColor: "#ffffff1a" },
                                    "&.Mui-expanded": {
                                        borderBottom: "1px solid #e4e4e450",
                                    },
                                }}
                            >
                                <b>{translate("workout_structure")}</b>
                            </AccordionSummary>
                            <AccordionDetails>
                                {exercises && (
                                    <WorkoutStructure
                                        workout={workout}
                                        exercises={exercises}
                                        notesAsTooltip
                                    />
                                )}
                            </AccordionDetails>
                        </Accordion>
                    )}
                    {workout.activityCount > 1 && (
                        <>
                            <hr />
                            {workout.avgVolume > 0 && (
                                <WorkoutVolumeChart
                                    activities={workout.activities}
                                />
                            )}
                        </>
                    )}
                    {workout.activities.length > 0 && (
                        <>
                            <hr />
                            <table>
                                <colgroup>
                                    {showVolume ? (
                                        <>
                                            <col className="col-130" />
                                            <col className="col-140" />
                                            <col className="col-250" />
                                            <col className="col-130" />
                                        </>
                                    ) : showReps ? (
                                        <>
                                            <col className="col-200" />
                                            <col className="col-150" />
                                            <col className="col-280" />
                                        </>
                                    ) : (
                                        <>
                                            <col className="col-370" />
                                            <col className="col-260" />
                                        </>
                                    )}
                                </colgroup>
                                <thead>
                                    <tr>
                                        <th>{translate("date")}</th>
                                        <th>{translate("time")}</th>
                                        {showVolume && (
                                            <th>{translate("volume")}</th>
                                        )}
                                        {showReps && (
                                            <th>{translate("repetitions")}</th>
                                        )}
                                    </tr>
                                </thead>
                                <tbody>
                                    {workout.activities.map((activity, idx) => {
                                        // Hidden activities show their totals, but don't compare
                                        const previous = activity.hideStats
                                            ? undefined
                                            : workout.activities
                                                  .slice(idx + 1)
                                                  .find((a) => !a.hideStats);
                                        const change = (
                                            value: number,
                                            prev: number | undefined,
                                        ) =>
                                            prev
                                                ? ` (${formatPercent((value - prev) / prev, 2, true)})`
                                                : "";
                                        return (
                                            <tr
                                                key={idx}
                                                className={`divider-bottom ${activity.hideStats ? "hidden-stats-activity" : ""}`}
                                            >
                                                <td className="text-center">
                                                    {formatTimeDate(
                                                        activity.date,
                                                    )}
                                                </td>
                                                <td className="text-center">
                                                    {formatDuration(
                                                        activity.time,
                                                    )}
                                                    {/* Estimated, for the activities with sets */}
                                                    {activity.timeRef > 0 &&
                                                        ` / ${formatDuration(activity.timeRef)}`}
                                                </td>
                                                {/* Done / planned, with the change from the previous activity */}
                                                {showVolume && (
                                                    <td className="text-center">
                                                        {formatNumber(
                                                            fromKg(
                                                                activity.volume,
                                                            ),
                                                            1,
                                                        )}
                                                        {" / "}
                                                        {formatNumber(
                                                            fromKg(
                                                                activity.volumeRef,
                                                            ),
                                                            1,
                                                        )}{" "}
                                                        {getWeightUnit()}
                                                        {change(
                                                            activity.volume,
                                                            previous?.volume,
                                                        )}
                                                    </td>
                                                )}
                                                {showReps && (
                                                    <td className="text-center">
                                                        {activity.reps}
                                                        {" / "}
                                                        {activity.repsRef}
                                                        {change(
                                                            activity.reps,
                                                            previous?.reps,
                                                        )}
                                                    </td>
                                                )}
                                            </tr>
                                        );
                                    })}
                                </tbody>
                            </table>
                        </>
                    )}
                </>
            }
        />
    );
}
