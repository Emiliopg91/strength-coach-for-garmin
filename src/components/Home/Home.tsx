import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { ActivityFrontDetails, ActivityUtils } from "@/utils/ActivityUtils";
import { useContext, useState } from "react";
import "@/styles/Home/Home.css";
import "@/styles/Activities/ActivityModal.css";
import { WorkoutDetails } from "@/utils/backend/models";
import { ActivityModal } from "../Activities/modals/ActivityModal";
import { WorkoutModal } from "../Workouts/modals/WorkoutModal";
import { WorkoutStepsModal } from "../Workouts/modals/WorkoutStepsModal";
import { Button } from "@mui/material";
import { ReportModal } from "../Report/modals/ReportModal";
import { ImportActivitiesMenu } from "../Activities/menus/ImportActivitiesMenu";
import { useHomeData } from "./useHomeData";
import { TrainingStatusCard } from "./cards/TrainingStatusCard";
import { LastActivityCard } from "./cards/LastActivityCard";
import { NextWorkoutCard } from "./cards/NextWorkoutCard";

export function Home() {
    const withLoading = useLoadingTask();
    const { translate, fromKg } = useContext(I18nSettingsContext);

    const {
        availableData,
        workload,
        stats,
        heatMapData,
        muscleSets,
        workout,
        rest,
        activity,
        refresh,
    } = useHomeData();

    const [workoutDetails, setWorkoutDetails] = useState<
        WorkoutDetails | undefined
    >(undefined);
    const [activityDetails, setActivityDetails] = useState<
        ActivityFrontDetails | undefined
    >(undefined);
    const [workoutEdit, setWorkoutEdit] = useState<WorkoutDetails | undefined>(
        undefined,
    );
    const [reportModal, setReportModal] = useState(false);

    const getActivityDetails = (timestamp: number) => {
        withLoading(BackendClient.getActivityDetails(timestamp)).then(
            (details) => {
                setActivityDetails(
                    ActivityUtils.detailsFromBackend(details, fromKg),
                );
            },
        );
    };

    const getWorkoutDetails = (id: number) => {
        withLoading(BackendClient.getWorkoutDetails(id)).then(
            setWorkoutDetails,
        );
    };

    const openEdit = (workout: number) => {
        withLoading(BackendClient.getWorkoutDetails(workout)).then(
            (details) => {
                setWorkoutDetails(undefined);
                setWorkoutEdit(details);
            },
        );
    };

    return (
        <>
            {!availableData && (
                <>
                    <h1 id="no-available-data">
                        {translate("no_available_data")}
                    </h1>
                    <h3 id="import-activities">
                        {translate("import_activity_to_begin")}
                    </h3>
                </>
            )}
            {availableData && (
                <>
                    <TrainingStatusCard
                        workload={workload}
                        heatMapData={heatMapData}
                        stats={stats}
                        muscleSets={muscleSets}
                    />
                    <LastActivityCard
                        activity={activity!}
                        onOpen={getActivityDetails}
                    />
                    <NextWorkoutCard
                        workout={workout}
                        rest={rest}
                        onOpen={getWorkoutDetails}
                        onOpenEdit={openEdit}
                    />
                </>
            )}

            <div>
                {activityDetails && (
                    <ActivityModal
                        activity={activityDetails}
                        onClose={() => setActivityDetails(undefined)}
                        onUpdate={() => {
                            refresh();
                        }}
                    />
                )}
            </div>

            <div>
                {workoutDetails && (
                    <WorkoutModal
                        workout={workoutDetails}
                        showEnable={false}
                        onClose={() => setWorkoutDetails(undefined)}
                        onOpenEdit={() => {
                            openEdit(workoutDetails.id);
                        }}
                    />
                )}
            </div>

            <div>
                {workoutEdit && (
                    <WorkoutStepsModal
                        workout={workoutEdit}
                        isEdit={true}
                        onClose={() => setWorkoutEdit(undefined)}
                    />
                )}
            </div>

            <div>
                {reportModal && (
                    <ReportModal
                        onClose={() => {
                            setReportModal(false);
                        }}
                    />
                )}
            </div>

            <div
                style={{ display: "flex", gap: 5 }}
                className="list-action-bar equal-width-children"
            >
                <ImportActivitiesMenu onImported={refresh} />
                <Button
                    variant="contained"
                    onClick={() => {
                        setReportModal(true);
                    }}
                >
                    {translate("generate_report")}
                </Button>
            </div>
        </>
    );
}
