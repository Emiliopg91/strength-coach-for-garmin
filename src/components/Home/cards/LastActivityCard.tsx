import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ActivityListItem } from "@/utils/backend/models";
import { useContext } from "react";

type Props = {
    activity: ActivityListItem;
    onOpen: (timestamp: number) => void;
};

/** Row with the most recent activity; clicking it opens its details. */
export function LastActivityCard({ activity, onOpen }: Props) {
    const { translate, formatTimeDate, formatNumber } =
        useContext(I18nSettingsContext);

    return (
        <div className="dashboard-box">
            <fieldset>
                <legend>{translate("last_activity")}</legend>
                <div className="list-layer">
                    <table>
                        <thead>
                            <tr>
                                <th className="text-center">
                                    {translate("date")}
                                </th>
                                <th className="text-center">
                                    {translate("sport")}
                                </th>
                                <th className="text-center">
                                    {translate("name")}
                                </th>
                                <th className="text-center">
                                    {translate("active_calories")}
                                </th>
                                <th className="text-center">
                                    {translate("workout_load")}
                                </th>
                            </tr>
                        </thead>

                        <tbody>
                            <tr
                                className="clickable-row"
                                onClick={() => onOpen(activity.timestamp)}
                            >
                                <td>{formatTimeDate(activity.timestamp)}</td>
                                <td>
                                    {translate("sport_" + activity.sport) +
                                        " - " +
                                        translate(
                                            "subsport_" +
                                                activity.sport +
                                                "_" +
                                                activity.sub_sport,
                                        )}
                                </td>
                                <td>{activity.name}</td>
                                <td>
                                    {formatNumber(activity.active_calories, 0)}
                                </td>
                                <td>
                                    {formatNumber(activity.training_load, 0)}
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </div>
            </fieldset>
        </div>
    );
}
