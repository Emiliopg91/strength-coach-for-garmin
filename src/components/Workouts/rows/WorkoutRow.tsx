import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { WorkoutListItem } from "@/utils/backend/models";
import { openableRow } from "@/utils/RowUtils";
import { useContext } from "react";
import { WorkoutActionsMenu } from "../menus/WorkoutActionsMenu";

type Props = {
    workout: WorkoutListItem;
    /** Date of its earliest plan from today on not done yet. */
    nextPlan: number | undefined;
    onSelect: (id: number) => void;
    onOpenEdit: (id: number) => void;
    onOpenDuplicate: (id: number) => void;
};

export function WorkoutRow({
    workout,
    nextPlan,
    onSelect,
    onOpenEdit,
    onOpenDuplicate,
}: Props) {
    const {
        translate,
        formatDuration,
        formatTimeDate,
        formatDate,
        formatNumber,
    } = useContext(I18nSettingsContext);

    return (
        <tr
            className={
                "clickable-row" + (workout.enabled ? "" : " workout-disabled")
            }
            {...openableRow(() => onSelect(workout.id))}
        >
            <td>
                {workout.name.length > 0 && <span>{workout.name}</span>}
                {workout.name.length == 0 && <span>{translate("other")}</span>}
            </td>
            <td>
                {workout.latestActivity &&
                    formatTimeDate(workout.latestActivity)}
            </td>
            <td>{nextPlan !== undefined && formatDate(nextPlan)}</td>
            <td className="num">
                {workout.avgTime > 0 && formatDuration(workout.avgTime)}
            </td>
            <td className="num">
                {workout.avgLoad > 0 && formatNumber(workout.avgLoad, 0)}
            </td>
            {/* Menu is portaled but React events still bubble to the row */}
            <td className="text-center" onClick={(e) => e.stopPropagation()}>
                {workout.hasSteps && (
                    <WorkoutActionsMenu
                        workoutId={workout.id}
                        workoutName={workout.name}
                        onOpenEdit={() => onOpenEdit(workout.id)}
                        onOpenDuplicate={() => onOpenDuplicate(workout.id)}
                        send={workout.enabled}
                        dense
                    />
                )}
            </td>
        </tr>
    );
}
