import { I18nSettingsContext } from "@/context/I18nSettingsContext";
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

/** Next planned workout or, without one, the suggested workout (or a rest recommendation). */
export function NextWorkoutCard({ workout, rest, onOpen, onOpenEdit }: Props) {
    const {
        translate,
        formatDuration,
        formatTimeDate,
        formatWeekday,
        formatNumber,
    } = useContext(I18nSettingsContext);

    const isPlanned = workout?.date !== undefined;

    // "Today", the day of the week within a week, or how many days away the planned workout is
    const formatPlannedDay = (date: number) => {
        const diff = differenceInCalendarDays(date * 1000, new Date());
        if (diff <= 0) return translate("today");
        if (diff <= 7) return formatWeekday(date);
        return translate("in_n_days", [String(diff)]);
    };

    return (
        <div className="dashboard-box">
            <fieldset>
                <legend>
                    {translate(
                        isPlanned
                            ? "next_planned_workout"
                            : "activity_suggestion",
                    )}
                </legend>
                {!isPlanned && rest && (
                    <div style={{ textAlign: "center" }}>
                        <p>{translate("rest_recommended")}</p>
                    </div>
                )}
                {workout && (isPlanned || !rest) && (
                    <div className="list-layer">
                        <table>
                            <thead>
                                <tr>
                                    {isPlanned && <th>{translate("date")}</th>}
                                    <th>{translate("workout")}</th>
                                    <th>{translate("latest_activity")}</th>
                                    <th className="num">
                                        {translate("average_duration")}
                                    </th>
                                    <th className="num">
                                        {translate("avg_workload")}
                                    </th>
                                    <th></th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr
                                    className="clickable-row"
                                    onClick={() => onOpen(workout.details.id)}
                                >
                                    {workout.date !== undefined && (
                                        <td>
                                            {formatPlannedDay(workout.date)}
                                        </td>
                                    )}
                                    <td>
                                        {workout.details.name.length > 0 && (
                                            <span>{workout.details.name}</span>
                                        )}
                                        {workout.details.name.length == 0 && (
                                            <span>{translate("other")}</span>
                                        )}
                                    </td>
                                    <td>
                                        {workout.details.latestActivity &&
                                            formatTimeDate(
                                                workout.details.latestActivity,
                                            )}
                                    </td>
                                    <td className="num">
                                        {formatDuration(
                                            workout.details.avgTime,
                                        )}
                                    </td>
                                    <td className="num">
                                        {formatNumber(
                                            workout.details.avgLoad,
                                            0,
                                        )}
                                    </td>
                                    <td
                                        className="text-center"
                                        onClick={(e) => e.stopPropagation()}
                                    >
                                        {workout.details.hasSteps && (
                                            <WorkoutActionsMenu
                                                workoutId={workout.details.id}
                                                onOpenEdit={() =>
                                                    onOpenEdit(
                                                        workout.details.id,
                                                    )
                                                }
                                                send={true}
                                                dense
                                            />
                                        )}
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                )}
            </fieldset>
        </div>
    );
}
