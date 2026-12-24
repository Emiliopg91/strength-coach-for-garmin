import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { WorkoutListItem } from "@/utils/backend/models";
import { openableRow } from "@/utils/RowUtils";
import { useContext } from "react";
import PriorityHighIcon from "@mui/icons-material/PriorityHigh";
import { Tooltip } from "@mui/material";
import { WorkoutActionsMenu } from "../menus/WorkoutActionsMenu";

type Props = {
    workout: WorkoutListItem;
    /** Date of its earliest plan from today on not done yet. */
    nextPlan: number | undefined;
    /** Whether something in it can't be loaded with the gym equipment. */
    unloadable: boolean;
    onSelect: (id: number) => void;
    onOpenEdit: (id: number) => void;
    onOpenDuplicate: (id: number) => void;
    onDelete: (id: number, name: string) => void;
};

export function WorkoutRow({
    workout,
    nextPlan,
    unloadable,
    onSelect,
    onOpenEdit,
    onOpenDuplicate,
    onDelete,
}: Props) {
    const {
        translate,
        formatTimeDate,
        formatDate,
        formatRelativeDate,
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
                {unloadable && (
                    <Tooltip title={translate("workout_unloadable")}>
                        <PriorityHighIcon className="warn-icon" />
                    </Tooltip>
                )}
                {workout.name.length > 0 && <span>{workout.name}</span>}
                {workout.name.length == 0 && <span>{translate("other")}</span>}
            </td>
            <td
                title={
                    workout.latestActivity
                        ? formatTimeDate(workout.latestActivity)
                        : undefined
                }
            >
                {workout.latestActivity &&
                    formatRelativeDate(workout.latestActivity)}
            </td>
            <td
                title={
                    nextPlan !== undefined ? formatDate(nextPlan) : undefined
                }
            >
                {nextPlan !== undefined && formatRelativeDate(nextPlan)}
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
                        onDelete={() => onDelete(workout.id, workout.name)}
                        send={workout.enabled}
                        dense
                    />
                )}
            </td>
        </tr>
    );
}
