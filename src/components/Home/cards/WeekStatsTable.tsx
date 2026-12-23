import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ActivityUtils } from "@/utils/ActivityUtils";
import { useContext } from "react";
import { HomeStats, PERIODS, PeriodStats } from "../useHomeData";

type Props = {
    stats: HomeStats;
};

/** Totals of today, this week and the previous one. */
export function WeekStatsTable({ stats }: Props) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);

    // "H:MM", e.g. "4:30", the hours without padding
    const formatHoursMinutes = (total: number) => {
        const minutes = Math.floor(total / 60);
        return `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, "0")}`;
    };

    // Average of the sets (or the exercises of each activity) of the period, not of its activities
    const formatAverage = (sum: number, sets: number) =>
        sets > 0 ? `${formatNumber(sum / sets, 0)} %` : "-";

    // A period with activities but none measured has no total, unlike one without activities
    const formatMeasured = (p: PeriodStats, total: number) =>
        p.activities > 0
            ? ActivityUtils.measured(total, (v) => formatNumber(v, 0))
            : formatNumber(0, 0);

    const rows: [string, (p: PeriodStats) => string][] = [
        ["activities", (p) => formatNumber(p.activities, 0)],
        ["total_load", (p) => formatMeasured(p, p.load)],
        ["intensity", (p) => formatAverage(p.intensitySum, p.intensitySets)],
        [
            "performance",
            (p) => formatAverage(p.performanceSum, p.performanceExercises),
        ],
        ["records", (p) => formatNumber(p.records, 0)],
        ["active_time", (p) => formatHoursMinutes(p.time)],
        ["active_calories", (p) => formatMeasured(p, p.kcal)],
    ];
    const headers: Record<(typeof PERIODS)[number], string> = {
        today: "today",
        thisWeek: "this_week",
        previousWeek: "previous_week",
    };

    return (
        <table className="week-stats">
            <thead>
                <tr>
                    <th></th>
                    {PERIODS.map((p) => (
                        <th key={p} className="num">
                            {translate(headers[p])}
                        </th>
                    ))}
                </tr>
            </thead>
            <tbody>
                {rows.map(([label, value]) => (
                    <tr key={label}>
                        <td>{translate(label)}</td>
                        {PERIODS.map((p) => (
                            <td key={p} className="num">
                                {value(stats[p])}
                            </td>
                        ))}
                    </tr>
                ))}
            </tbody>
        </table>
    );
}
