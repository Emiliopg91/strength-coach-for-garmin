import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ActivityUtils } from "@/utils/ActivityUtils";
import { ActivityListItem } from "@/utils/backend/models";
import { useContext } from "react";

type Props = {
    /** Undefined without activities in the period Home loads. */
    activity: ActivityListItem | undefined;
    onOpen: (timestamp: number) => void;
};

/**
 * Sport, name, day and totals of the last activity, the name first for strength, which opens with a click on its sport; without
 * one, how to import them.
 */
export function LastActivityCard({ activity, onOpen }: Props) {
    const { translate, formatNumber, formatRelativeDay, formatTime } =
        useContext(I18nSettingsContext);

    if (!activity) {
        return (
            <div className="home-card">
                <span className="home-label">{translate("last_activity")}</span>
                <span className="home-block-title home-empty-title">
                    {translate("no_recent_activities")}
                </span>
                <div className="home-muted">
                    {translate("import_activities_hint")}
                </div>
            </div>
        );
    }

    const formatWhole = (value: number) => formatNumber(value, 0);
    const hasName = activity.name.length > 0;
    const when = translate("day_at_time", [
        formatRelativeDay(activity.timestamp, hasName),
        formatTime(activity.timestamp),
    ]);

    const sport =
        translate("sport_" + activity.sport) +
        " - " +
        translate("subsport_" + activity.sport + "_" + activity.subSport);
    // A strength activity's name is its workout, which tells it apart better than the sport; the
    // name of the others is where they took place, so the sport goes first
    const nameFirst = hasName && ActivityUtils.isStrength(activity);
    const title = nameFirst ? activity.name : sport;
    const line = nameFirst
        ? `${sport}, ${when}`
        : hasName
          ? `${activity.name}, ${when}`
          : when;

    // Each text takes one line; the full one shows on hover when cut
    return (
        <div className="home-card">
            <span className="home-label">{translate("last_activity")}</span>
            <button
                type="button"
                className="home-link home-block-title"
                title={title}
                onClick={() => onOpen(activity.timestamp)}
            >
                {title}
            </button>
            <div className="home-card-line" title={line}>
                {line}
            </div>
            <div className="home-muted">
                {translate("active_kcal_load", [
                    ActivityUtils.measured(
                        activity.activeCalories,
                        formatWhole,
                    ),
                    ActivityUtils.measured(activity.trainingLoad, formatWhole),
                ])}
            </div>
        </div>
    );
}
