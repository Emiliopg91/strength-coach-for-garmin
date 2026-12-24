import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ActivityListItem } from "@/utils/backend/models";
import { ActivityUtils } from "@/utils/ActivityUtils";
import { openableRow } from "@/utils/RowUtils";
import { useContext } from "react";
import { RecordTrophy } from "@/components/Activities/RecordTrophy";

type Props = {
    activity: ActivityListItem;
    onSelect: (timestamp: number) => void;
    onToggleCompare: (activity: ActivityListItem) => void;
    selectedForCompare: boolean;
};

export function ActivityRow({
    activity,
    selectedForCompare,
    onSelect,
    onToggleCompare,
}: Props) {
    const { translate, formatTimeDate, formatNumber, formatDuration } =
        useContext(I18nSettingsContext);
    const formatWhole = (value: number) => formatNumber(value, 0);

    return (
        <tr
            {...openableRow(() => onSelect(activity.timestamp))}
            onContextMenu={(e) => {
                e.preventDefault();
                onToggleCompare(activity);
            }}
            className={`clickable-row ${selectedForCompare ? "row-compare-selected" : ""}`}
        >
            <td className="text-center">
                <RecordTrophy
                    current={activity.hasRecord}
                    past={activity.hadRecord}
                    small
                />
            </td>
            <td>{formatTimeDate(activity.timestamp)}</td>
            <td>
                {translate("sport_" + activity.sport) +
                    " - " +
                    translate(
                        "subsport_" + activity.sport + "_" + activity.subSport,
                    )}
            </td>
            <td>{activity.name}</td>
            <td className="num">{formatDuration(activity.timerTime)}</td>
            <td className="num">
                {ActivityUtils.measured(activity.activeCalories, formatWhole)}
            </td>
            <td className="num">
                {ActivityUtils.measured(activity.trainingLoad, formatWhole)}
            </td>
        </tr>
    );
}
