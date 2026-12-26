import { BackendClient } from "@/utils/backend/client";
import { openableRow } from "@/utils/RowUtils";
import { useContext, useState } from "react";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { useBackendList } from "@/hooks/useBackendList";
import { useBatchedRows } from "@/hooks/useBatchedRows";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BackendListener } from "@/utils/backend/listener";
import { DailyHealthItem } from "@/utils/backend/models";
import { HealthUtils } from "@/utils/HealthUtils";
import { HealthChart } from "./charts/HealthChart";
import { HealthDetailsModal } from "./modals/HealthDetailsModal";
import { Button } from "@mui/material";
import { AppContext } from "@/context/AppContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import "@/styles/Health/Health.css";

const NONE = "-";

function HealthRow({
    day,
    dailyResting,
    onSelect,
}: {
    day: DailyHealthItem;
    /** Calories burned at rest in a whole day, if known */
    dailyResting: number | undefined;
    onSelect: (day: DailyHealthItem) => void;
}) {
    const { translate, formatDate, formatNumber } =
        useContext(I18nSettingsContext);
    const value = (v: number | null, unit = "") =>
        v == null ? NONE : `${formatNumber(v, 0)}${unit}`;
    const hrvStatus = HealthUtils.hrvStatus(day);
    const asleep = HealthUtils.sleepSeconds(day);
    const projected = HealthUtils.projectedCalories(day, dailyResting);
    // Of a day not over yet, the balance it is heading to
    const balance = HealthUtils.calorieBalance({
        caloriesConsumed: day.caloriesConsumed,
        caloriesTotal: projected ?? day.caloriesTotal,
    });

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
            <td className="num">
                {value(day.caloriesTotal)}
                {day.caloriesTotal != null &&
                    day.caloriesActive != null &&
                    ` (${value(day.caloriesActive)})`}
                {projected !== undefined && ` / ${value(projected)}`}
            </td>
            <td className="num">
                {value(day.caloriesConsumed)}
                {balance !== undefined &&
                    ` (${balance > 0 ? "+" : balance < 0 ? "−" : ""}${value(Math.abs(balance))})`}
            </td>
        </tr>
    );
}

export function HealthList() {
    const { translate } = useContext(I18nSettingsContext);
    const { reloadMacrosMismatch } = useContext(AppContext);

    const [days, , refreshList, loaded, refreshQuietly] = useBackendList(
        BackendClient.getDailyHealth,
        [],
    );
    useBackendEvent<void>(BackendListener.onDailyHealthAdded, refreshQuietly);
    // The coach may record the macros
    useBackendEvent<void>(BackendListener.onDataChanged, refreshQuietly);
    const [visibleDays, sentinel] = useBatchedRows(days);
    const [details, setDetails] = useState<DailyHealthItem>();
    const withLoading = useLoadingTask();
    const dailyResting = HealthUtils.dailyRestingCalories(days);

    const refresh = () => {
        refreshList();
        reloadMacrosMismatch();
    };

    const sync = () => {
        withLoading(BackendClient.importHealthFromConnect()).then(refresh);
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
                        <HealthChart days={days} actions={actions} />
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
                                <th className="num">
                                    {translate("total_calories")}
                                </th>
                                <th className="num">
                                    {translate("consumed_calories")}
                                </th>
                            </tr>
                        </thead>
                        <tbody>
                            {visibleDays.map((day) => (
                                <HealthRow
                                    key={day.date}
                                    day={day}
                                    dailyResting={dailyResting}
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
                    onSaved={refresh}
                />
            )}
        </>
    );
}
