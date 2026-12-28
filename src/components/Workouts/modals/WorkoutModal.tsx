import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ExerciseListItem, WorkoutDetails } from "@/utils/backend/models";
import { useContext, useState } from "react";
import {
    Accordion,
    AccordionDetails,
    AccordionSummary,
    IconButton,
    Switch,
    Tooltip,
} from "@mui/material";
import ExpandMoreIcon from "@mui/icons-material/ExpandMore";
import AutoAwesomeIcon from "@mui/icons-material/AutoAwesome";
import DeleteIcon from "@mui/icons-material/Delete";
import { AssistantContext } from "@/context/AssistantContext";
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
    /** Offers to delete it. */
    onDelete?: () => void;
};

export function WorkoutModal({
    workout: initialWorkout,
    showEnable,
    onClose,
    onUpdate,
    onOpenEdit,
    onOpenDuplicate,
    onDelete,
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
    } = useContext(I18nSettingsContext);
    const { exercisesCatalog, reloadUnloadableWorkouts } =
        useContext(AppContext);
    const assistant = useContext(AssistantContext);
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
        // From the background: without the overlay
        if (ids.includes(initialWorkout.id)) {
            BackendClient.getWorkoutDetails(initialWorkout.id).then(setWorkout);
        }
    });

    // The assistant may change it, asked from here, or delete it
    useBackendEvent<void>(BackendListener.onDataChanged, () => {
        BackendClient.getWorkoutDetails(initialWorkout.id)
            .then((details) => {
                setWorkout(details);
                setEnabled(details.enabled);
            })
            .catch(onClose);
    });

    const toggleEnabled = () => {
        withLoading(BackendClient.setWorkoutStatus(workout.id, !enabled)).then(
            () => {
                if (onUpdate) {
                    onUpdate(workout.id, !enabled);
                }
                onSuggestChange!(!enabled);
                setEnabled((prev) => !prev);
                reloadUnloadableWorkouts();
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

    const askAssistant = () => {
        assistant.askAbout({
            kind: "workout",
            id: String(workout.id),
            label: workout.name,
        });
    };

    const steps = WorkoutUtils.parseWorkoutSteps(workout.steps, fromKg);

    const estimatedTime = WorkoutUtils.calculateTime(steps, exercisesCatalog);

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
                // Unnamed is "other", the activities of no workout
                workout.name.length > 0 ? (
                    <>
                        {assistant.available && (
                            <Tooltip title={translate("assistant_ask_about")}>
                                <IconButton
                                    aria-label={translate(
                                        "assistant_ask_about",
                                    )}
                                    onClick={askAssistant}
                                >
                                    <AutoAwesomeIcon />
                                </IconButton>
                            </Tooltip>
                        )}
                        {onDelete && (
                            <Tooltip title={translate("delete_workout")}>
                                <IconButton
                                    aria-label={translate("delete_workout")}
                                    onClick={onDelete}
                                >
                                    <DeleteIcon />
                                </IconButton>
                            </Tooltip>
                        )}
                        {workout.steps.length > 0 && (
                            <WorkoutActionsMenu
                                workoutId={workout.id}
                                workoutName={workout.name}
                                ask={false}
                                onOpenEdit={() => onOpenEdit(workout)}
                                onOpenDuplicate={
                                    onOpenDuplicate &&
                                    (() => onOpenDuplicate(workout))
                                }
                                onNotesRecalculated={reload}
                                send={workout.enabled}
                            />
                        )}
                    </>
                ) : undefined
            }
            body={
                <>
                    <div className="details-panel">
                        <div>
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
                                                    0,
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
                                                                0,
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
                            className="collapsible-panel"
                        >
                            <AccordionSummary
                                expandIcon={<ExpandMoreIcon />}
                                className="collapsible-summary"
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
                                        <th className="text-left">
                                            {translate("date")}
                                        </th>
                                        <th className="num">
                                            {translate("time")}
                                        </th>
                                        {showVolume && (
                                            <th className="num">
                                                {translate("volume")}
                                            </th>
                                        )}
                                        {showReps && (
                                            <th className="num">
                                                {translate("repetitions")}
                                            </th>
                                        )}
                                    </tr>
                                </thead>
                                <tbody>
                                    {workout.activities.map((activity, idx) => {
                                        return (
                                            <tr
                                                key={idx}
                                                className={`divider-bottom ${activity.hideStats ? "hidden-stats-activity" : ""}`}
                                            >
                                                <td>
                                                    {formatTimeDate(
                                                        activity.date,
                                                    )}
                                                </td>
                                                <td className="num">
                                                    {formatDuration(
                                                        activity.time,
                                                    )}
                                                    {/* Estimated, for the activities with sets */}
                                                    {activity.timeRef > 0 &&
                                                        ` / ${formatDuration(activity.timeRef)}`}
                                                </td>
                                                {/* Done / planned */}
                                                {showVolume && (
                                                    <td className="num">
                                                        {formatNumber(
                                                            fromKg(
                                                                activity.volume,
                                                            ),
                                                            0,
                                                        )}
                                                        {" / "}
                                                        {formatNumber(
                                                            fromKg(
                                                                activity.volumeRef,
                                                            ),
                                                            0,
                                                        )}{" "}
                                                        {getWeightUnit()}
                                                    </td>
                                                )}
                                                {showReps && (
                                                    <td className="num">
                                                        {activity.reps}
                                                        {" / "}
                                                        {activity.repsRef}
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
