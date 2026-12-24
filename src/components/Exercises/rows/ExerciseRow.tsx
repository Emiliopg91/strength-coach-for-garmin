import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ActivityUtils } from "@/utils/ActivityUtils";
import { openableRow } from "@/utils/RowUtils";
import { useContext } from "react";
import PriorityHighIcon from "@mui/icons-material/PriorityHigh";
import TrendingDownIcon from "@mui/icons-material/TrendingDown";
import { Tooltip } from "@mui/material";
import { ExerciseListEntry } from "../ExercisesList";

type Props = {
    exercise: ExerciseListEntry;
    onSelect: (category: number, id: number) => void;
};

export function ExerciseRow({ exercise, onSelect }: Props) {
    const { translate, fromKg, getWeightUnit, formatNumber, formatDate } =
        useContext(I18nSettingsContext);
    const { exerciseName } = useContext(AppContext);

    const e1rm = ActivityUtils.exact1rm(
        exercise.weight,
        exercise.reps,
        exercise.unilateral,
    );

    return (
        <tr
            className={`clickable-row ${exercise.active ? "" : "unused-exercise"}`}
            {...openableRow(() => onSelect(exercise.category, exercise.id))}
        >
            <td>
                {exercise.progression && !exercise.stall && (
                    <Tooltip title={translate("progression_suggested")}>
                        <PriorityHighIcon className="warn-icon" />
                    </Tooltip>
                )}
                {exercise.progression && exercise.stall && (
                    <Tooltip title={translate("deload_suggested")}>
                        <TrendingDownIcon className="warn-icon" />
                    </Tooltip>
                )}
                {exerciseName(exercise.category, exercise.id)}
            </td>
            <td className="num">
                {exercise.used &&
                    exercise.reps +
                        "x" +
                        formatNumber(fromKg(exercise.weight), 1, 0) +
                        " " +
                        getWeightUnit()}
            </td>
            <td className="num">
                {exercise.used && formatDate(exercise.date)}
            </td>
            <td className="num">
                {exercise.used && exercise.weight && exercise.reps
                    ? formatNumber(fromKg(e1rm), 1) + " " + getWeightUnit()
                    : null}
            </td>
            <td className="num">
                {exercise.used &&
                exercise.bodyweight &&
                exercise.weight &&
                exercise.reps
                    ? formatNumber(e1rm / exercise.bodyweight, 2)
                    : null}
            </td>
        </tr>
    );
}
