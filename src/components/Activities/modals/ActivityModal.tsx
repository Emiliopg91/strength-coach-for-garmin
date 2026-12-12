import { useLoadingTask } from "@/hooks/useLoadingTask";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BackendClient } from "@/utils/backend/client";
import { lazy, Suspense, useContext, useState } from "react";
import { Button, IconButton, TextareaAutosize, Tooltip } from "@mui/material";
import DeleteIcon from "@mui/icons-material/Delete";
import DownloadIcon from "@mui/icons-material/Download";
import { ActivityFrontDetails } from "@/utils/ActivityUtils";
import { ActivityDetailsTable } from "../tables/ActivityDetailsTable";
import { ActivityHeartRateChart } from "../charts/ActivityHeartRateChart";
import { ActivitySetsTable } from "../tables/ActivitySetsTable";
import "@/styles/Activities/ActivityModal.css";
import { MuscleModel } from "../../Exercises/charts/MuscleModel";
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
    const { translate, toKg } = useContext(I18nSettingsContext);
    const { connectUser } = useContext(AppContext);
    const [confirmDelete, setConfirmDelete] = useState(false);
    const [originalActivity] = useState(activity);
    const [localActivity, setLocalActivity] = useState({ ...activity });
    const [notes, setNotes] = useState(activity.notes);

    const changed =
        notes != originalActivity.notes ||
        localActivity.steps.some((step, idx) =>
            stepChanged(originalActivity.steps[idx], step),
        );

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

    const saveChanges = () => {
        const update: ActivityUpdate = {
            timestamp: localActivity.timestamp,
            sets: [],
            notes: notes.length > 0 ? notes : null,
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
        withLoading(BackendClient.saveActivityChanges(update)).then(() => {
            onUpdate();
            onClose();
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

    return (
        <Modal
            size="sm"
            onClose={onClose}
            header={
                localActivity.name.length > 0 ? (
                    <span>{localActivity.name}</span>
                ) : (
                    <span>
                        {translate("sport_" + localActivity.sport) +
                            " - " +
                            translate(
                                "subsport_" +
                                    localActivity.sport +
                                    "_" +
                                    localActivity.subSport,
                            )}
                    </span>
                )
            }
            actions={
                <>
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
                                <MuscleModel
                                    primary={localActivity.primaryMuscles}
                                    secondary={localActivity.secondaryMuscles}
                                />
                            </div>
                        )}
                    </div>
                    {localActivity.hrBreathData.length > 0 && (
                        <>
                            <hr />
                            <ActivityHeartRateChart
                                hrBreathData={localActivity.hrBreathData}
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
                    <div>
                        <TextareaAutosize
                            minRows={4}
                            placeholder={translate("activity_notes")}
                            value={notes}
                            style={{
                                width: "100%",
                                backgroundColor: "#202020",
                                color: "white",
                                resize: "none",
                            }}
                            onChange={(e) => {
                                updateNote(e.target.value);
                            }}
                        />
                    </div>
                    <div className="activity-sets-actions">
                        <Button
                            id="import-button"
                            variant="contained"
                            disabled={!changed}
                            className="full-width-button"
                            onClick={saveChanges}
                        >
                            {translate("update_activity")}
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
