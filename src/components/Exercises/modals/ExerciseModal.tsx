import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ExerciseDetails, ProgressionSuggestion } from "@/utils/backend/models";
import { CSSProperties, MouseEvent, useContext, useState } from "react";
import { Button, IconButton, Switch, TextField, Tooltip } from "@mui/material";
import AutoAwesomeIcon from "@mui/icons-material/AutoAwesome";
import { AssistantContext } from "@/context/AssistantContext";
import { exerciseSubjectId } from "@/utils/AssistantUtils";
import { ExerciseVolumeChart } from "../charts/ExerciseVolumeChart";
import { ExerciseRepsChart } from "../charts/ExerciseRepsChart";
import { ActivityUtils } from "@/utils/ActivityUtils";
import { RecordTrophy } from "@/components/Activities/RecordTrophy";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { BackendListener } from "@/utils/backend/listener";
import { MuscleModel } from "../charts/MuscleModel";
import { AppContext } from "@/context/AppContext";
import { Modal } from "@/components/Dialogs/Modal";
import { ExerciseEquipmentButton } from "./equipment/ExerciseEquipmentButton";
import { useProgression } from "./progression/useProgression";
import { ProgressionParametersRow } from "./progression/ProgressionParametersRow";
import { ProgressionStatusCell } from "./progression/ProgressionStatusCell";
import { ProgressionSuggestionBox } from "./progression/ProgressionSuggestionBox";
import "@/styles/Home/Home.css";
import "@/styles/Exercises/ExerciseModal.css";

type Props = {
    exercise: ExerciseDetails;
    suggestion: ProgressionSuggestion | null;
    onProgressionApplied: () => void;
    onSuggestionChange: (sug: ProgressionSuggestion | null) => void;
    onClose: () => void;
    /** The exercise changed outside the dialog: gets it again. */
    onReload: () => void;
};

export function ExerciseModal({
    exercise,
    suggestion: suggestionInput,
    onClose,
    onProgressionApplied,
    onSuggestionChange,
    onReload,
}: Props) {
    const { translate, fromKg, getWeightUnit, formatTimeDate, formatNumber } =
        useContext(I18nSettingsContext);
    const {
        updateExerciseNotes,
        exerciseName,
        categoryName,
        reloadUnloadableWorkouts,
    } = useContext(AppContext);
    const assistant = useContext(AssistantContext);

    const askAssistant = () => {
        assistant.askAbout({
            kind: "exercise",
            id: exerciseSubjectId(exercise.category, exercise.id),
            label: exerciseName(exercise.category, exercise.id),
        });
    };

    const [unilateral, setUnilateral] = useState(exercise.unilateral);
    const [hoveredMuscle, setHoveredMuscle] = useState<
        { muscle: string; style: CSSProperties } | undefined
    >(undefined);

    // Name of the worked muscle under the pointer. Fixed, so the scrolling content of the dialog
    // doesn't cut it, and opening towards the center of the window
    const onMuscleHover = (muscle: string | undefined, event: MouseEvent) => {
        if (
            !muscle ||
            !(
                exercise.primaryMuscles.includes(muscle) ||
                exercise.secondaryMuscles.includes(muscle)
            )
        ) {
            setHoveredMuscle(undefined);
            return;
        }
        const horizontal =
            event.clientX > window.innerWidth / 2
                ? { right: window.innerWidth - event.clientX }
                : { left: event.clientX };
        setHoveredMuscle({
            muscle,
            style: {
                ...horizontal,

                top: event.clientY,
            },
        });
    };
    // Equipment changes since it opened, to check again whether the suggestion can be loaded
    const [equipmentChanges, setEquipmentChanges] = useState(0);
    const [notes, setNotes] = useState(exercise.notes);
    const [originalNotes, setOriginalNotes] = useState(() => exercise.notes);
    const loadingTask = useLoadingTask();
    // Reset to the new prop during render instead of in an effect
    const [prevExercise, setPrevExercise] = useState(exercise);
    if (prevExercise !== exercise) {
        setPrevExercise(exercise);
        setUnilateral(exercise.unilateral);
        setNotes(exercise.notes);
        setOriginalNotes(exercise.notes);
    }

    const progressionState = useProgression(
        exercise,
        unilateral,
        suggestionInput,
        onSuggestionChange,
        onProgressionApplied,
    );
    const { progression, suggestion, progressionStatus, toggleProgression } =
        progressionState;

    // The assistant may change it, asked from here. What is being edited is kept
    useBackendEvent<void>(BackendListener.onDataChanged, () => {
        if (notes === originalNotes && !progressionState.edited) {
            onReload();
        }
    });

    const toggleUnilateral = () => {
        loadingTask(
            BackendClient.setExerciseUnilateral(
                exercise.category,
                exercise.id,
                !unilateral,
            ),
        ).then(() => {
            setUnilateral((prev) => !prev);
            reloadUnloadableWorkouts();
        });
    };

    const saveNotes = () => {
        loadingTask(
            BackendClient.saveExerciseNotes(
                exercise.category,
                exercise.id,
                notes ?? "",
            ),
        ).then(() => {
            setOriginalNotes(notes);
            updateExerciseNotes(exercise.category, exercise.id, notes ?? "");
        });
    };

    return (
        <Modal
            size="sm"
            onClose={onClose}
            header={<span>{exerciseName(exercise.category, exercise.id)}</span>}
            actions={
                <>
                    {assistant.available && (
                        <Tooltip title={translate("assistant_ask_about")}>
                            <IconButton
                                aria-label={translate("assistant_ask_about")}
                                onClick={askAssistant}
                            >
                                <AutoAwesomeIcon />
                            </IconButton>
                        </Tooltip>
                    )}
                    <ExerciseEquipmentButton
                        exercise={exercise}
                        unilateral={unilateral}
                        onChange={() => setEquipmentChanges((prev) => prev + 1)}
                    />
                </>
            }
            body={
                <>
                    <div className="details-panel">
                        <div>
                            <table id="workout-details-table">
                                <colgroup>
                                    <col className="col-180" />
                                    <col />
                                    <col />
                                </colgroup>
                                <tbody>
                                    <tr>
                                        <td>{translate("category")}:</td>
                                        <td>
                                            {categoryName(exercise.category)}
                                        </td>
                                    </tr>
                                    {Object.keys(exercise.activities).length >
                                        0 && (
                                        <>
                                            <tr>
                                                <td>{translate("rm")}:</td>
                                                <td>
                                                    {formatNumber(
                                                        fromKg(
                                                            ActivityUtils.exact1rm(
                                                                exercise.weight,
                                                                exercise.reps,
                                                                unilateral,
                                                            ),
                                                        ),
                                                        1,
                                                    ) +
                                                        " " +
                                                        getWeightUnit()}
                                                </td>
                                            </tr>
                                            <tr>
                                                <td>
                                                    {translate(
                                                        "personal_record",
                                                    )}
                                                    :
                                                </td>
                                                <td>
                                                    {exercise.reps +
                                                        "x" +
                                                        formatNumber(
                                                            fromKg(
                                                                exercise.weight,
                                                            ),
                                                            1,
                                                            0,
                                                        ) +
                                                        " " +
                                                        getWeightUnit()}
                                                </td>
                                            </tr>
                                            <tr>
                                                <td>
                                                    {translate("record_date")}:
                                                </td>
                                                <td>
                                                    {formatTimeDate(
                                                        exercise.prDate,
                                                    )}
                                                </td>
                                            </tr>
                                        </>
                                    )}
                                    <tr>
                                        <td>{translate("unilateral")}:</td>
                                        <td>
                                            <Switch
                                                checked={unilateral}
                                                onChange={toggleUnilateral}
                                                slotProps={{
                                                    input: {
                                                        "aria-label":
                                                            translate(
                                                                "unilateral",
                                                            ),
                                                    },
                                                }}
                                            />
                                        </td>
                                    </tr>
                                    <tr>
                                        <td>
                                            {translate(
                                                "progression_suggestion",
                                            )}
                                            :
                                        </td>
                                        <td>
                                            <Switch
                                                checked={progression}
                                                onChange={toggleProgression}
                                                slotProps={{
                                                    input: {
                                                        "aria-label": translate(
                                                            "progression_suggestion",
                                                        ),
                                                    },
                                                }}
                                            />
                                        </td>
                                    </tr>
                                </tbody>
                            </table>
                        </div>
                        <div>
                            {(exercise.primaryMuscles.length > 0 ||
                                exercise.secondaryMuscles.length > 0) && (
                                <div className="activity-muscle-model muscle-map">
                                    <MuscleModel
                                        primary={exercise.primaryMuscles}
                                        secondary={exercise.secondaryMuscles}
                                        onHover={onMuscleHover}
                                    />
                                    {hoveredMuscle && (
                                        <div
                                            className="heatmap-tooltip muscle-map-tooltip in-window"
                                            style={hoveredMuscle.style}
                                        >
                                            {translate(
                                                "muscle_" +
                                                    hoveredMuscle.muscle,
                                            )}
                                        </div>
                                    )}
                                </div>
                            )}
                        </div>
                    </div>
                    <table id="workout-details-table">
                        <colgroup>
                            <col className="col-180" />
                            <col />
                            <col />
                        </colgroup>
                        <tbody>
                            {progression && (
                                <ProgressionParametersRow
                                    progression={progressionState}
                                />
                            )}
                            {progression && progressionStatus && (
                                <tr>
                                    <td>{translate("current_progression")}:</td>
                                    <td>
                                        <ProgressionStatusCell
                                            progression={progressionState}
                                            unilateral={unilateral}
                                        />
                                    </td>
                                </tr>
                            )}
                            <tr>
                                <td colSpan={2}>
                                    <TextField
                                        label={translate("notes")}
                                        type="text"
                                        maxRows={1}
                                        size="small"
                                        className="exercise-notes"
                                        value={notes ?? ""}
                                        slotProps={{
                                            htmlInput: {
                                                maxLength: 200,
                                            },
                                        }}
                                        onChange={(e) =>
                                            setNotes(e.target.value)
                                        }
                                    />
                                    <Button
                                        variant="contained"
                                        className="field-side-button"
                                        disabled={originalNotes === notes}
                                        onClick={saveNotes}
                                    >
                                        {translate("save")}
                                    </Button>
                                </td>
                            </tr>
                        </tbody>
                    </table>
                    {progression && suggestion && (
                        <ProgressionSuggestionBox
                            key={`${unilateral}-${equipmentChanges}`}
                            category={exercise.category}
                            id={exercise.id}
                            suggestion={suggestion}
                            onApply={progressionState.applySuggestion}
                            onDismiss={progressionState.dismissSuggestion}
                        />
                    )}
                    {Object.keys(exercise.activities).length > 0 && (
                        <>
                            <hr />
                            <ExerciseVolumeChart
                                series={exercise.activities}
                                exercise={exercise}
                            />
                            <ExerciseRepsChart
                                series={exercise.activities}
                                unilateral={unilateral}
                            />
                            <table className="full-width">
                                <colgroup>
                                    <col className="col-350" />
                                    <col />
                                    <col className="col-120" />
                                </colgroup>
                                <thead>
                                    <tr>
                                        <th className="text-left">
                                            {translate("workout")}
                                        </th>
                                        <th></th>
                                        <th className="num">
                                            {translate("series")}
                                        </th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {exercise.workouts.map((workout) => {
                                        return exercise.activities[
                                            workout
                                        ].series.map((activity, idx) => (
                                            <tr key={`${workout}-${idx}`}>
                                                {idx === 0 && (
                                                    <td
                                                        className="divider-bottom"
                                                        rowSpan={
                                                            exercise.activities[
                                                                workout
                                                            ].series.length
                                                        }
                                                    >
                                                        {workout.split(
                                                            "\n",
                                                        )[0] +
                                                            " @ " +
                                                            formatTimeDate(
                                                                parseInt(
                                                                    workout.split(
                                                                        "\n",
                                                                    )[1],
                                                                ),
                                                            )}
                                                    </td>
                                                )}
                                                <td
                                                    className={
                                                        idx ===
                                                        exercise.activities[
                                                            workout
                                                        ].series.length -
                                                            1
                                                            ? "text-right divider-bottom"
                                                            : "text-right"
                                                    }
                                                >
                                                    <RecordTrophy
                                                        current={activity.pr}
                                                        past={activity.wasPr}
                                                        small
                                                    />
                                                </td>
                                                <td
                                                    className={`num${
                                                        idx ===
                                                        exercise.activities[
                                                            workout
                                                        ].series.length -
                                                            1
                                                            ? " divider-bottom"
                                                            : ""
                                                    }`}
                                                >
                                                    {activity.reps}x
                                                    {formatNumber(
                                                        fromKg(
                                                            activity.weight ??
                                                                0,
                                                        ),
                                                        1,
                                                        0,
                                                    ) +
                                                        " " +
                                                        getWeightUnit()}
                                                </td>
                                            </tr>
                                        ));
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
