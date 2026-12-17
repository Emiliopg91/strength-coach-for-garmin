import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ActivityListItem } from "@/utils/backend/models";
import { useContext } from "react";
import EmojiEventsIcon from "@mui/icons-material/EmojiEvents";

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

    return (
        <tr
            onClick={() => onSelect(activity.timestamp)}
            onContextMenu={(e) => {
                e.preventDefault();
                onToggleCompare(activity);
            }}
            className={`clickable-row ${selectedForCompare ? "row-compare-selected" : ""}`}
        >
            <td className="text-center">
                {activity.hasRecord && (
                    <EmojiEventsIcon fontSize="small" className="trophy-icon" />
                )}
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
            <td className="num">{formatNumber(activity.activeCalories, 0)}</td>
            <td className="num">{formatNumber(activity.trainingLoad, 0)}</td>
        </tr>
    );
}
