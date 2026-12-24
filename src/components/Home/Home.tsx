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
import { Button, useMediaQuery } from "@mui/material";
import DescriptionOutlinedIcon from "@mui/icons-material/DescriptionOutlined";
import { ReportModal } from "../Report/modals/ReportModal";
import { ImportActivitiesMenu } from "../Activities/menus/ImportActivitiesMenu";
import { useHomeData } from "./useHomeData";
import { LastActivityCard } from "./cards/LastActivityCard";
import { NextWorkoutCard } from "./cards/NextWorkoutCard";
import { WeekStatsTable } from "./cards/WeekStatsTable";
import { WorkloadChart } from "./charts/WorkloadChart";
import { MuscleMap } from "./charts/MuscleMap";
import { Heatmap } from "./charts/Heatmap";

interface HomeProps {
    /// Opens the list of activities filtered by a day, already formatted
    onOpenDay: (date: string) => void;
}

export function Home({ onOpenDay }: HomeProps) {
    const withLoading = useLoadingTask();
    const { translate, fromKg } = useContext(I18nSettingsContext);

    const {
        workload,
        stats,
        heatMapData,
        muscleSets,
        strengthWeeks,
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
    // Smaller buttons in narrow windows, so they fit by the title
    const buttonSize = useMediaQuery("(min-width: 1100px)")
        ? "medium"
        : "small";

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

    // Zone of today's load, which names the training status; none without activities to compute it
    const today = workload[workload.length - 1];
    const status = translate(
        today
            ? "load_status_" +
                  ActivityUtils.loadZone(
                      today.current,
                      today.lower,
                      today.lower + today.upper,
                  )
            : "load_status_none",
    );

    // Nothing to report without activities in the last year: none in the period Home loads, and the
    // year's heatmap has no day with load or records
    const hasData =
        activity !== undefined ||
        (heatMapData ?? []).some((month) =>
            month.some(([load, records]) => load > 0 || records > 0),
        );

    const openEdit = (workout: number) => {
        withLoading(BackendClient.getWorkoutDetails(workout)).then(
            (details) => {
                setWorkoutDetails(undefined);
                setWorkoutEdit(details);
            },
        );
    };

    return (
        <div className="home">
            <header className="home-header">
                <h1>
                    {translate("training_status_x", [
                        status.toLocaleLowerCase(),
                    ])}
                </h1>
                <div className="home-actions">
                    <ImportActivitiesMenu
                        onImported={refresh}
                        inline
                        size={buttonSize}
                    />
                    <Button
                        variant="contained"
                        startIcon={<DescriptionOutlinedIcon />}
                        disabled={!hasData}
                        size={buttonSize}
                        onClick={() => {
                            setReportModal(true);
                        }}
                    >
                        {translate("generate_report")}
                    </Button>
                </div>
            </header>

            <div className="home-top">
                <section className="home-load">
                    <WorkloadChart workload={workload} />
                </section>
                <aside className="home-side">
                    <NextWorkoutCard
                        workout={workout}
                        rest={rest}
                        onOpen={getWorkoutDetails}
                        onOpenEdit={openEdit}
                    />
                    <LastActivityCard
                        activity={activity}
                        onOpen={getActivityDetails}
                    />
                </aside>
            </div>
            <div className="home-middle">
                <section className="home-week">
                    <h2>{translate("recent_activity")}</h2>
                    <WeekStatsTable stats={stats} />
                </section>
                <section className="home-muscles">
                    <h2>{translate("muscle_load")}</h2>
                    <MuscleMap
                        data={muscleSets}
                        strengthWeeks={strengthWeeks}
                    />
                </section>
            </div>
            <section className="home-year">
                <Heatmap data={heatMapData} onOpenDay={onOpenDay} />
            </section>

            {activityDetails && (
                <ActivityModal
                    activity={activityDetails}
                    onClose={() => setActivityDetails(undefined)}
                    onUpdate={() => {
                        refresh();
                    }}
                />
            )}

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

            {workoutEdit && (
                <WorkoutStepsModal
                    workout={workoutEdit}
                    isEdit={true}
                    onClose={() => {
                        setWorkoutEdit(undefined);
                        // The edit may change the estimates of the next workout
                        refresh();
                    }}
                />
            )}

            {reportModal && (
                <ReportModal
                    onClose={() => {
                        setReportModal(false);
                    }}
                />
            )}
        </div>
    );
}
