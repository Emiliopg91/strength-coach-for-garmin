import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { ActivityFrontDetails, ActivityUtils } from "@/utils/ActivityUtils";
import { BackendClient } from "@/utils/backend/client";
import { FormControl, MenuItem, Select, Switch, Tooltip } from "@mui/material";
import { useContext, useState } from "react";

type Props = {
    activity: ActivityFrontDetails;
    /// Called once the activity joined or left the stats, so the views showing them reload
    onStatsChange: () => void;
};

export function ActivityDetailsTable({ activity, onStatsChange }: Props) {
    const withLoading = useLoadingTask();
    const {
        translate,
        toKm,
        fromKm,
        fromKg,
        getDistanceUnit,
        getWeightUnit,
        formatDuration,
        formatTimeDate,
        formatNumber,
    } = useContext(I18nSettingsContext);
    const formatWhole = (value: number) => formatNumber(value, 0);
    const [rpe, setRpe] = useState(activity.rpe);
    const [feeling, setFeeling] = useState(activity.feeling);
    const [hideStats, setHideStats] = useState(activity.hideStats);
    const [hideReport, setHideReport] = useState(activity.hideReport);

    const updateRpe = (value: number) => {
        withLoading(
            BackendClient.setActivityRpe(activity.timestamp, value),
        ).then(() => setRpe(value));
    };

    const updateFeeling = (value: number) => {
        withLoading(
            BackendClient.setActivityFeeling(activity.timestamp, value),
        ).then(() => setFeeling(value));
    };

    const updateHideStats = (value: boolean) => {
        withLoading(
            BackendClient.setActivityHideStats(activity.timestamp, value),
        ).then(() => {
            setHideStats(value);
            onStatsChange();
        });
    };

    const updateHideReport = (value: boolean) => {
        withLoading(
            BackendClient.setActivityHideReport(activity.timestamp, value),
        ).then(() => setHideReport(value));
    };

    return (
        <table id="activity-details-table">
            <colgroup>
                <col className="col-200" />
                <col className="col-200" />
                <col />
            </colgroup>
            <tbody>
                <tr>
                    <td>{translate("date")}:</td>
                    <td>{formatTimeDate(activity.timestamp)}</td>
                </tr>
                <tr>
                    <td>{translate("time")}:</td>
                    <td>{ActivityUtils.times(activity, formatDuration)}</td>
                </tr>
                <tr>
                    <td>{translate("calories")}:</td>
                    <td>
                        {ActivityUtils.measured(
                            activity.activeCalories,
                            (v) => `${formatWhole(v)} kcal`,
                        )}
                    </td>
                </tr>
                {activity.distance != null && activity.distance > 0 && (
                    <>
                        <tr>
                            <td>{translate("distance")}:</td>
                            <td>
                                {formatNumber(fromKm(activity.distance), 2)}{" "}
                                {getDistanceUnit()}
                            </td>
                        </tr>
                        <tr>
                            <td>{translate("speed")}:</td>
                            <td>
                                {formatNumber(
                                    fromKm(
                                        activity.distance /
                                            (activity.timerTime / 3600),
                                    ),
                                    2,
                                )}{" "}
                                {getDistanceUnit()}/h (
                                {formatDuration(
                                    toKm(
                                        activity.timerTime / activity.distance,
                                    ),
                                )}{" "}
                                min/{getDistanceUnit()}){" "}
                            </td>
                        </tr>
                    </>
                )}
                {activity.volume > 0 && (
                    <tr>
                        <td>{translate("volume")}:</td>
                        <td>
                            {formatNumber(fromKg(activity.volume), 0) +
                                " " +
                                getWeightUnit()}
                        </td>
                    </tr>
                )}
                {activity.intensity !== null && (
                    <tr>
                        <td>{translate("intensity")}:</td>
                        <td>
                            <Tooltip title={translate("intensity_tooltip")}>
                                <span>
                                    {formatNumber(activity.intensity, 0)} %
                                </span>
                            </Tooltip>
                        </td>
                    </tr>
                )}
                {activity.performance !== null && (
                    <tr>
                        <td>{translate("performance")}:</td>
                        <td>
                            <Tooltip
                                title={translate("performance_average_tooltip")}
                            >
                                <span>
                                    {formatNumber(activity.performance, 0)} %
                                </span>
                            </Tooltip>
                        </td>
                    </tr>
                )}
                <tr>
                    <td>{translate("workout_load")}:</td>
                    <td>
                        {ActivityUtils.measured(
                            activity.trainingLoad,
                            formatWhole,
                        )}
                    </td>
                </tr>
                {activity.aerobicEffect != null &&
                    activity.anaerobicEffect != null && (
                        <tr>
                            <td>{translate("aerobic_anaerobic_effect")}:</td>
                            <td>
                                {formatNumber(activity.aerobicEffect, 1) +
                                    " / " +
                                    formatNumber(activity.anaerobicEffect, 1)}
                            </td>
                        </tr>
                    )}
                {activity.bodyBatteryStart != null &&
                    activity.bodyBatteryEnd != null && (
                        <tr>
                            <td>{translate("body_battery")}:</td>
                            <td>
                                {`${activity.bodyBatteryStart} → ${activity.bodyBatteryEnd} (${formatWhole(
                                    activity.bodyBatteryEnd -
                                        activity.bodyBatteryStart,
                                )})`}
                            </td>
                        </tr>
                    )}
                <tr className="activity-details-select-row">
                    <td>{translate("rpe")}:</td>
                    <td>
                        <FormControl fullWidth size="small">
                            <Select
                                labelId="activity-rpe-label"
                                id="activity-rpe"
                                value={rpe ?? ""}
                                onChange={(e) =>
                                    updateRpe(Number(e.target.value))
                                }
                            >
                                {Array.from(
                                    { length: 10 },
                                    (_, i) => i + 1,
                                ).map((rpe) => (
                                    <MenuItem key={rpe} value={rpe}>
                                        {rpe + " - " + translate("rpe_" + rpe)}
                                    </MenuItem>
                                ))}
                            </Select>
                        </FormControl>
                    </td>
                </tr>
                <tr className="activity-details-select-row">
                    <td>{translate("feeling")}:</td>
                    <td>
                        <FormControl fullWidth size="small">
                            <Select
                                labelId="activity-feeling-label"
                                id="activity-feeling"
                                value={feeling ?? ""}
                                onChange={(e) =>
                                    updateFeeling(Number(e.target.value))
                                }
                            >
                                {Array.from({ length: 5 }, (_, i) => i).map(
                                    (feel) => (
                                        <MenuItem key={feel} value={feel}>
                                            {feel +
                                                " - " +
                                                translate("feeling_" + feel)}
                                        </MenuItem>
                                    ),
                                )}
                            </Select>
                        </FormControl>
                    </td>
                </tr>
                {/* Only strength sessions count for the stats and the report */}
                {ActivityUtils.isStrength(activity) && (
                    <>
                        <tr>
                            <td>{translate("hide_stats")}:</td>
                            <td>
                                <Tooltip
                                    title={translate("hide_stats_tooltip")}
                                >
                                    <Switch
                                        size="small"
                                        checked={hideStats}
                                        onChange={(e) =>
                                            updateHideStats(e.target.checked)
                                        }
                                    />
                                </Tooltip>
                            </td>
                        </tr>
                        <tr>
                            <td>{translate("hide_report")}:</td>
                            <td>
                                <Tooltip
                                    title={translate("hide_report_tooltip")}
                                >
                                    <Switch
                                        size="small"
                                        checked={hideReport}
                                        onChange={(e) =>
                                            updateHideReport(e.target.checked)
                                        }
                                    />
                                </Tooltip>
                            </td>
                        </tr>
                    </>
                )}
                {activity.device && (
                    <tr>
                        <td>{translate("imported_from")}:</td>
                        <td>{activity.device}</td>
                    </tr>
                )}
            </tbody>
        </table>
    );
}
