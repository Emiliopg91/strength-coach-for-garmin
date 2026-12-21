import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { WorkoutUtils } from "@/utils/WorkoutUtils";
import { differenceInCalendarDays } from "date-fns";
import { useContext } from "react";
import { WorkoutActionsMenu } from "../../Workouts/menus/WorkoutActionsMenu";
import { NextWorkout } from "../useHomeData";

type Props = {
    workout: NextWorkout | undefined;
    rest: boolean;
    onOpen: (id: number) => void;
    onOpenEdit: (id: number) => void;
};

/**
 * Next planned workout or, without one, the suggested workout, a rest recommendation, or how to get
 * workouts when none is enabled.
 */
export function NextWorkoutCard({ workout, rest, onOpen, onOpenEdit }: Props) {
    const {
        translate,
        formatDuration,
        formatNumber,
        formatRelativeDay,
        formatLongDate,
        formatTime,
        fromKg,
        getWeightUnit,
    } = useContext(I18nSettingsContext);
    const { exercisesCatalog } = useContext(AppContext);

    const isPlanned = workout?.date !== undefined;
    const showRest = !isPlanned && rest;

    // Today or tomorrow before the date, which alone would hide how close it is
    const formatPlannedDay = (date: number) => {
        const long = formatLongDate(date);
        if (differenceInCalendarDays(date * 1000, new Date()) <= 1) {
            return `${formatRelativeDay(date)}, ${long}`;
        }
        return long.charAt(0).toUpperCase() + long.slice(1);
    };

    const details = workout?.details;
    const steps = WorkoutUtils.parseWorkoutSteps(workout?.steps ?? [], fromKg);
    const estimatedTime = WorkoutUtils.calculateTime(steps, exercisesCatalog);
    const estimatedWeight = WorkoutUtils.calculateWeight(steps);
    // Takes one line; the full name shows on hover when cut
    const name =
        details && details.name.length > 0 ? details.name : translate("other");

    return (
        <div className="home-card">
            <div className="home-card-header">
                <span className="home-label">
                    {translate(
                        isPlanned
                            ? "next_planned_workout"
                            : "activity_suggestion",
                    )}
                </span>
                {!showRest && details?.hasSteps && (
                    <WorkoutActionsMenu
                        workoutId={details.id}
                        workoutName={details.name}
                        onOpenEdit={() => onOpenEdit(details.id)}
                        send={true}
                        dense
                        more
                    />
                )}
            </div>
            {showRest && <p>{translate("rest_recommended")}</p>}
            {/* Nothing to plan or suggest: no workouts enabled */}
            {!showRest && !workout && (
                <>
                    <span className="home-card-title home-empty-title">
                        {translate("no_workouts")}
                    </span>
                    <div className="home-muted">
                        {translate("create_workout_hint")}
                    </div>
                </>
            )}
            {!showRest && details && (
                <>
                    <button
                        type="button"
                        className="home-link home-card-title"
                        title={name}
                        onClick={() => onOpen(details.id)}
                    >
                        {name}
                    </button>
                    {workout.date !== undefined && (
                        <div className="home-card-line">
                            {formatPlannedDay(workout.date)}
                        </div>
                    )}
                    {(estimatedTime > 0 || estimatedWeight > 0) && (
                        <div className="home-card-stats">
                            {estimatedTime > 0 && (
                                <div>
                                    <span className="home-label">
                                        {translate("estimated_time")}
                                    </span>
                                    <span className="home-stat">
                                        {formatDuration(estimatedTime)}
                                    </span>
                                </div>
                            )}
                            {estimatedWeight > 0 && (
                                <div>
                                    <span className="home-label">
                                        {translate("estimated_weight")}
                                    </span>
                                    <span className="home-stat">
                                        {formatNumber(estimatedWeight, 0)}{" "}
                                        {getWeightUnit()}
                                    </span>
                                </div>
                            )}
                        </div>
                    )}
                    {details.latestActivity && (
                        <div className="home-muted">
                            {translate("last_done", [
                                translate("day_at_time", [
                                    formatRelativeDay(
                                        details.latestActivity,
                                        true,
                                    ),
                                    formatTime(details.latestActivity),
                                ]),
                            ])}
                        </div>
                    )}
                </>
            )}
        </div>
    );
}
