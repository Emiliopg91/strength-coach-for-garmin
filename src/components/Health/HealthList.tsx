import { BackendClient } from "@/utils/backend/client";
import { openableRow } from "@/utils/RowUtils";
import { useContext, useState } from "react";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { useBackendList } from "@/hooks/useBackendList";
import { useBatchedRows } from "@/hooks/useBatchedRows";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BackendListener } from "@/utils/backend/listener";
import { HealthItem } from "@/utils/backend/models";
import { HealthChartView, HealthUtils } from "@/utils/HealthUtils";
import { HealthChart } from "./charts/HealthChart";
import { HealthDetailsModal } from "./modals/HealthDetailsModal";
import { Button } from "@mui/material";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import "@/styles/Health/Health.css";

const NONE = "-";
const CHART_VIEWS: HealthChartView[] = ["hrv", "sleep", "stress", "steps"];

function HealthRow({
    day,
    onSelect,
}: {
    day: HealthItem;
    onSelect: (day: HealthItem) => void;
}) {
    const { translate, formatDate, formatNumber } =
        useContext(I18nSettingsContext);
    const value = (v: number | null, unit = "") =>
        v == null ? NONE : `${formatNumber(v, 0)}${unit}`;
    const hrvStatus = HealthUtils.hrvStatus(day);
    const asleep = HealthUtils.sleepSeconds(day);

    return (
        <tr
            {...openableRow(() => onSelect(day))}
            className={`clickable-row ${day.pending ? "health-pending" : ""}`}
            title={day.pending ? translate("health_day_pending") : undefined}
        >
            <td>{formatDate(day.date)}</td>
            <td className="num health-hrv">
                <span className={hrvStatus ? `hrv-${hrvStatus}` : undefined}>
                    {value(day.hrv)}
                </span>
                {day.hrvBaselineLow != null &&
                    day.hrvBaselineHigh != null &&
                    ` (${day.hrvBaselineLow}-${day.hrvBaselineHigh})`}
            </td>
            <td className="num">
                {asleep === undefined ? NONE : HealthUtils.sleepTime(asleep)}
            </td>
            <td className="num">{value(day.stress)}</td>
            <td className="num">
                {value(day.bodyBatteryLatest)}
                {(day.bodyBatteryCharged != null ||
                    day.bodyBatteryDrained != null) &&
                    ` (+${value(day.bodyBatteryCharged)} / −${value(day.bodyBatteryDrained)})`}
            </td>
            <td className="num">
                {value(day.steps)}
                {day.stepsGoal != null && ` / ${value(day.stepsGoal)}`}
            </td>
        </tr>
    );
}

export function HealthList() {
    const { translate } = useContext(I18nSettingsContext);

    const [days, , refreshList, loaded, refreshQuietly] = useBackendList(
        BackendClient.getHealth,
        [],
    );
    useBackendEvent<void>(BackendListener.onHealthAdded, refreshQuietly);
    const [visibleDays, sentinel] = useBatchedRows(days);
    const [details, setDetails] = useState<HealthItem>();
    const withLoading = useLoadingTask();

    const sync = () => {
        withLoading(BackendClient.importHealthFromConnect()).then(refreshList);
    };

    // Nothing until the days arrive, so it doesn't say there are none meanwhile
    if (!loaded) {
        return null;
    }

    const actions = (
        <div className="list-actions">
            <Button variant="contained" onClick={sync}>
                {translate("sync_health")}
            </Button>
        </div>
    );

    return (
        <>
            {days.length < 2 && <div className="list-header">{actions}</div>}
            {days.length == 0 ? (
                <div className="list-layer health-empty">
                    <h3>{translate("no_health_data")}</h3>
                    <p>{translate("no_health_data_hint")}</p>
                </div>
            ) : (
                <div className="list-layer">
                    {days.length > 1 && (
                        <HealthChart
                            days={days}
                            views={CHART_VIEWS}
                            actions={actions}
                        />
                    )}

                    <table>
                        <thead>
                            <tr>
                                <th>{translate("date")}</th>
                                <th className="num health-hrv">
                                    {translate("hrv")}
                                </th>
                                <th className="num">{translate("sleep")}</th>
                                <th className="num">{translate("stress")}</th>
                                <th className="num">
                                    {translate("body_battery")}
                                </th>
                                <th className="num">
                                    {translate("daily_steps")}
                                </th>
                            </tr>
                        </thead>
                        <tbody>
                            {visibleDays.map((day) => (
                                <HealthRow
                                    key={day.date}
                                    day={day}
                                    onSelect={setDetails}
                                />
                            ))}
                            {sentinel}
                        </tbody>
                    </table>
                </div>
            )}
            {details && (
                <HealthDetailsModal
                    day={details}
                    onClose={() => setDetails(undefined)}
                />
            )}
        </>
    );
}
