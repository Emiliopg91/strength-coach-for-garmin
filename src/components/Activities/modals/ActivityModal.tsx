import { useLoadingTask } from "@/hooks/useLoadingTask";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { BackendClient } from "@/utils/backend/client";
import { BackendListener } from "@/utils/backend/listener";
import { lazy, Suspense, useContext, useState } from "react";
import { Button, IconButton, TextField, Tooltip } from "@mui/material";
import DeleteIcon from "@mui/icons-material/Delete";
import DownloadIcon from "@mui/icons-material/Download";
import AutoAwesomeIcon from "@mui/icons-material/AutoAwesome";
import { AssistantContext } from "@/context/AssistantContext";
import { ActivityFrontDetails, ActivityUtils } from "@/utils/ActivityUtils";
import { ActivityDetailsTable } from "../tables/ActivityDetailsTable";
import { ActivityHeartRateChart } from "../charts/ActivityHeartRateChart";
import { ActivitySetsTable } from "../tables/ActivitySetsTable";
import "@/styles/Activities/ActivityModal.css";
import { ExercisesMuscleModel } from "../../Exercises/charts/ExercisesMuscleModel";
import { ActivityStepDto, ActivityUpdate } from "@/utils/backend/models";
import { Modal } from "@/components/Dialogs/Modal";
import { AppContext } from "@/context/AppContext";
import { ConfirmDialog } from "../../Dialogs/ConfirmDialog";

// Keeps leaflet out of the startup bundle
const ActivityMap = lazy(() =>
    import("../charts/ActivityMap").then((m) => ({ default: m.ActivityMap })),
);

// Whether the editable fields of a set differ from the stored ones
const stepChanged = (original: ActivityStepDto, step: ActivityStepDto) =>
    step.reps != original.reps ||
    step.repsRef != original.repsRef ||
    step.weight != original.weight ||
    step.weightRef != original.weightRef ||
    step.exCat != original.exCat ||
    step.exId != original.exId;

type Props = {
    activity: ActivityFrontDetails;
    onClose: () => void;
    onUpdate: () => void;
};

export function ActivityModal({ activity, onClose, onUpdate }: Props) {
    const withLoading = useLoadingTask();
    const { translate, toKg, fromKg, formatDate } =
        useContext(I18nSettingsContext);
    const { connectUser } = useContext(AppContext);
    const assistant = useContext(AssistantContext);
    const [confirmDelete, setConfirmDelete] = useState(false);
    // What is stored, updated as the sets or the notes are saved
    const [originalActivity, setOriginalActivity] = useState(activity);
    const [localActivity, setLocalActivity] = useState({ ...activity });
    const [notes, setNotes] = useState(activity.notes);

    // Each once, for the muscles they work
    const exercises = [
        ...new Map(
            localActivity.steps.flatMap(({ exCat, exId }) =>
                exCat == null || exId == null
                    ? []
                    : [[`${exCat}-${exId}`, { exCat, exId }] as const],
            ),
        ).values(),
    ];
    const notesChanged = notes != originalActivity.notes;
    const setsChanged = localActivity.steps.some((step, idx) =>
        stepChanged(originalActivity.steps[idx], step),
    );
    const changed = notesChanged || setsChanged;

    // The assistant may change it, asked from here, or delete it. What is being edited is kept
    useBackendEvent<void>(BackendListener.onDataChanged, () => {
        if (changed) {
            return;
        }
        BackendClient.getActivityDetails(activity.timestamp)
            .then((details) => {
                const stored = ActivityUtils.detailsFromBackend(
                    details,
                    fromKg,
                );
                setOriginalActivity(stored);
                setLocalActivity({ ...stored });
                setNotes(stored.notes);
            })
            .catch(onClose);
    });

    const updateSerieExercise = (
        idx: number,
        newCat: number,
        newId: number,
    ) => {
        setLocalActivity((prev) => {
            const steps = prev.steps.map((s, i) =>
                i == idx ? { ...s, exCat: newCat, exId: newId } : s,
            );

            return { ...prev, steps };
        });
    };

    const updateSerieRepsWeight = (
        idx: number,
        field: "reps" | "weight" | "repsRef" | "weightRef",
        value: number | null,
    ) => {
        setLocalActivity((prev) => {
            const steps = prev.steps.slice();
            steps[idx] = { ...steps[idx], [field]: value };

            return {
                ...prev,
                steps,
            };
        });
    };

    const updateNote = (notes: string) => {
        setNotes(notes);
        setLocalActivity((prev) => ({ ...prev, notes }));
    };

    const saveSets = () => {
        const update: ActivityUpdate = {
            timestamp: localActivity.timestamp,
            sets: [],
        };
        localActivity.steps.forEach((steps, serIdx) => {
            if (stepChanged(originalActivity.steps[serIdx], steps)) {
                update.sets.push({
                    ...steps,
                    weight: steps.weight === null ? null : toKg(steps.weight),
                    weightRef:
                        steps.weightRef === null ? null : toKg(steps.weightRef),
                });
            }
        });
        withLoading(BackendClient.saveActivitySets(update)).then(() => {
            onUpdate();
            // Kept open while the notes are unsaved, or they would be lost
            if (notesChanged) {
                setOriginalActivity((prev) => ({
                    ...prev,
                    steps: localActivity.steps,
                }));
            } else {
                onClose();
            }
        });
    };

    const saveNotes = () => {
        withLoading(
            BackendClient.saveActivityNotes(
                localActivity.timestamp,
                notes.length > 0 ? notes : null,
            ),
        ).then(() => {
            setOriginalActivity((prev) => ({ ...prev, notes }));
        });
    };

    const downloadActivity = () => {
        withLoading(BackendClient.downloadActivity(localActivity.timestamp));
    };

    const deleteActivity = () => {
        setConfirmDelete(false);
        withLoading(BackendClient.deleteActivity(localActivity.timestamp)).then(
            () => {
                onUpdate();
                onClose();
            },
        );
    };

    const title =
        localActivity.name.length > 0
            ? localActivity.name
            : translate("sport_" + localActivity.sport) +
              " - " +
              translate(
                  "subsport_" +
                      localActivity.sport +
                      "_" +
                      localActivity.subSport,
              );

    const askAssistant = () => {
        assistant.askAbout({
            kind: "activity",
            id: String(localActivity.timestamp),
            label: `${title} · ${formatDate(localActivity.timestamp)}`,
        });
    };

    return (
        <Modal
            size="sm"
            onClose={onClose}
            header={<span>{title}</span>}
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
                    <Tooltip title={translate("delete_activity")}>
                        <IconButton
                            aria-label={translate("delete_activity")}
                            onClick={() => setConfirmDelete(true)}
                        >
                            <DeleteIcon />
                        </IconButton>
                    </Tooltip>
                    <Tooltip title={translate("download_activity")}>
                        {/* A disabled button fires no events, the tooltip needs this wrapper */}
                        <span>
                            <IconButton
                                aria-label={translate("download_activity")}
                                disabled={changed}
                                onClick={downloadActivity}
                            >
                                <DownloadIcon />
                            </IconButton>
                        </span>
                    </Tooltip>
                </>
            }
            body={
                <>
                    {localActivity.valid_points.length > 0 && (
                        <>
                            <Suspense
                                fallback={<div className="activity-map" />}
                            >
                                <ActivityMap
                                    validPoints={localActivity.valid_points}
                                    gpsSegments={localActivity.gps_segments}
                                    startPoint={localActivity.start_point}
                                    finishPoint={localActivity.finish_point}
                                    laps={localActivity.laps}
                                />
                            </Suspense>
                            <hr />
                        </>
                    )}
                    <div className="activity-details-row">
                        <ActivityDetailsTable
                            activity={localActivity}
                            onStatsChange={onUpdate}
                        />
                        {(localActivity.primaryMuscles.length > 0 ||
                            localActivity.secondaryMuscles.length > 0) && (
                            <div className="activity-muscle-model">
                                <ExercisesMuscleModel exercises={exercises} />
                            </div>
                        )}
                    </div>
                    <div className="activity-notes">
                        <TextField
                            label={translate("notes")}
                            type="text"
                            size="small"
                            fullWidth
                            value={notes}
                            onChange={(e) => updateNote(e.target.value)}
                        />
                        <Button
                            variant="contained"
                            disabled={!notesChanged}
                            onClick={saveNotes}
                            className="field-button"
                        >
                            {translate("save")}
                        </Button>
                    </div>
                    {localActivity.hrBreathData.length > 0 && (
                        <>
                            <hr />
                            <ActivityHeartRateChart
                                hrBreathData={localActivity.hrBreathData}
                                steps={localActivity.steps}
                                hrRanges={localActivity.hrRanges}
                                zonesTimes={localActivity.zones_times}
                                timerTime={localActivity.timerTime}
                            />
                            <br />
                        </>
                    )}
                    {localActivity.steps &&
                        Object.keys(localActivity.steps).length > 0 && (
                            <ActivitySetsTable
                                series={localActivity.steps}
                                onUpdateSerieRepsWeight={updateSerieRepsWeight}
                                onUpdateSerieExercise={updateSerieExercise}
                            />
                        )}
                    <div className="activity-sets-actions">
                        <Button
                            id="import-button"
                            variant="contained"
                            disabled={!setsChanged}
                            className="full-width-button"
                            onClick={saveSets}
                        >
                            {translate("update_sets")}
                        </Button>
                    </div>
                    {confirmDelete && (
                        <ConfirmDialog
                            title="delete_activity"
                            message={
                                connectUser
                                    ? "confirm_delete_activity_connect"
                                    : "confirm_delete_activity"
                            }
                            confirmLabel="delete"
                            onConfirm={deleteActivity}
                            onCancel={() => setConfirmDelete(false)}
                        />
                    )}
                </>
            }
        />
    );
}
