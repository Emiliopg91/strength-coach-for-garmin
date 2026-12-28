import { HealthChart } from "@/components/Health/charts/HealthChart";
import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { useBackendList } from "@/hooks/useBackendList";
import { useBatchedRows } from "@/hooks/useBatchedRows";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { BackendListener } from "@/utils/backend/listener";
import { HealthChartView, HealthUtils } from "@/utils/HealthUtils";
import { NutritionDay, NutritionUtils } from "@/utils/NutritionUtils";
import { openableRow } from "@/utils/RowUtils";
import { Button } from "@mui/material";
import { useContext, useState } from "react";
import { FoodLibraryModal } from "./modals/FoodLibraryModal";
import { NutritionDetailsModal } from "./modals/NutritionDetailsModal";
import "@/styles/Health/Health.css";
import "@/styles/Nutrition/Nutrition.css";

const NONE = "-";
const CHART_VIEWS: HealthChartView[] = ["calories", "macros"];

function NutritionRow({
    day,
    dailyResting,
    onSelect,
}: {
    day: NutritionDay;
    /** Calories burned at rest in a whole day, if known */
    dailyResting: number | undefined;
    onSelect: (day: NutritionDay) => void;
}) {
    const { translate, formatDate, formatNumber } =
        useContext(I18nSettingsContext);
    const value = (v: number | null, unit = "") =>
        v == null ? NONE : `${formatNumber(v, 0)}${unit}`;
    // The estimates are of the whole day already
    const projected = day.caloriesEstimated
        ? undefined
        : HealthUtils.projectedCalories(day, dailyResting);
    // Of a day not over yet, the balance it is heading to
    const balance = HealthUtils.calorieBalance({
        caloriesConsumed: day.caloriesConsumed,
        caloriesTotal: projected ?? day.caloriesTotal,
    });

    return (
        <tr
            {...openableRow(() => onSelect(day))}
            className={`clickable-row ${day.pending ? "health-pending" : ""}`}
            title={NutritionUtils.note(day, translate)}
        >
            <td>{formatDate(day.date)}</td>
            <td className="num">{value(day.caloriesConsumed)}</td>
            <td className="num">
                {day.caloriesEstimated && "≈ "}
                {value(day.caloriesTotal)}
                {projected !== undefined && ` / ${value(projected)}`}
            </td>
            <td className="num">
                {balance === undefined
                    ? NONE
                    : `${balance > 0 ? "+" : balance < 0 ? "−" : ""}${value(Math.abs(balance))}`}
            </td>
            <td className="num">{value(day.protein, " g")}</td>
            <td className="num">{value(day.carbs, " g")}</td>
            <td className="num">{value(day.fat, " g")}</td>
        </tr>
    );
}

/** The calories and macronutrients of each day, with what Connect tells of them if there is a session. */
export function NutritionList() {
    const { translate } = useContext(I18nSettingsContext);
    const { user, activitiesVersion, connectUser } = useContext(AppContext);

    const [days, , refreshList, loaded, refreshQuietly] = useBackendList(
        () =>
            Promise.all([
                BackendClient.getNutrition(),
                BackendClient.getActivities(null),
                BackendClient.getBodyComposition(),
            ]).then(([items, activities, compositions]) =>
                NutritionUtils.days(
                    items,
                    activities,
                    compositions,
                    user,
                    Date.now(),
                ),
            ),
        [activitiesVersion, user],
    );
    useBackendEvent<void>(BackendListener.onNutritionAdded, refreshQuietly);
    // The weights are those of the estimated calories
    useBackendEvent<void>(
        BackendListener.onBodyCompositionAdded,
        refreshQuietly,
    );
    // The coach may record the macros
    useBackendEvent<void>(BackendListener.onDataChanged, refreshQuietly);
    const [visibleDays, sentinel] = useBatchedRows(days);
    // By its date, as the food logged changes the day while it is open
    const [detailsDate, setDetailsDate] = useState<number>();
    const details = days.find((day) => day.date === detailsDate);
    const [libraryOpen, setLibraryOpen] = useState(false);
    const withLoading = useLoadingTask();
    const dailyResting = HealthUtils.dailyRestingCalories(days);

    const sync = () => {
        withLoading(BackendClient.importNutritionFromConnect()).then(
            refreshList,
        );
    };

    if (!loaded) {
        return null;
    }

    return (
        <>
            <div className="list-layer">
                <HealthChart
                    days={days}
                    views={CHART_VIEWS}
                    actions={
                        connectUser != null && (
                            <div className="list-actions">
                                <Button onClick={() => setLibraryOpen(true)}>
                                    {translate("favorites_and_recipes")}
                                </Button>
                                <Button variant="contained" onClick={sync}>
                                    {translate("sync_health")}
                                </Button>
                            </div>
                        )
                    }
                />

                <table>
                    <thead>
                        <tr>
                            <th>{translate("date")}</th>
                            <th className="num">
                                {translate("consumed_calories")}
                            </th>
                            <th className="num">
                                {translate("total_calories")}
                            </th>
                            <th className="num">
                                {translate("calorie_balance")}
                            </th>
                            <th className="num">{translate("protein")}</th>
                            <th className="num">{translate("carbs")}</th>
                            <th className="num">{translate("fat")}</th>
                        </tr>
                    </thead>
                    <tbody>
                        {visibleDays.map((day) => (
                            <NutritionRow
                                key={day.date}
                                day={day}
                                dailyResting={dailyResting}
                                onSelect={(selected) =>
                                    setDetailsDate(selected.date)
                                }
                            />
                        ))}
                        {sentinel}
                    </tbody>
                </table>
            </div>
            {libraryOpen && (
                <FoodLibraryModal onClose={() => setLibraryOpen(false)} />
            )}
            {details && (
                <NutritionDetailsModal
                    day={details}
                    onClose={() => setDetailsDate(undefined)}
                    onSaved={refreshList}
                />
            )}
        </>
    );
}
