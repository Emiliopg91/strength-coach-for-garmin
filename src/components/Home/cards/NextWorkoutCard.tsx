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
                                    {isPlanned && (
                                        <th className="text-center">
                                            {translate("date")}
                                        </th>
                                    )}
                                    <th className="text-center">
                                        {translate("workout")}
                                    </th>
                                    <th className="text-center">
                                        {translate("latest_activity")}
                                    </th>
                                    <th className="text-center">
                                        {translate("average_duration")}
                                    </th>
                                    <th className="text-center">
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
                                        <td className="text-center">
                                            {formatPlannedDay(workout.date)}
                                        </td>
                                    )}
                                    <td className="text-center">
                                        {workout.details.name.length > 0 && (
                                            <span>{workout.details.name}</span>
                                        )}
                                        {workout.details.name.length == 0 && (
                                            <span>{translate("other")}</span>
                                        )}
                                    </td>
                                    <td>
                                        {workout.details.latest_activity &&
                                            formatTimeDate(
                                                workout.details.latest_activity,
                                            )}
                                    </td>
                                    <td>
                                        {formatDuration(
                                            workout.details.avg_time,
                                        )}
                                    </td>
                                    <td>
                                        {formatNumber(
                                            workout.details.avg_load,
                                            0,
                                        )}
                                    </td>
                                    <td onClick={(e) => e.stopPropagation()}>
                                        {workout.details.has_steps && (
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
