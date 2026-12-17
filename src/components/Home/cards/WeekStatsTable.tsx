import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useContext } from "react";
import { HomeStats, PERIODS, PeriodStats } from "../useHomeData";

type Props = {
    stats: HomeStats;
};

/** Totals of today, this week and the previous one. */
export function WeekStatsTable({ stats }: Props) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);

    // "HH:MM:SS", always with the hours, so the column lines up
    const formatHoursMinutesSeconds = (total: number) => {
        const seconds = Math.floor(total);
        const pad = (n: number) => String(n).padStart(2, "0");
        return `${pad(Math.floor(seconds / 3600))}:${pad(Math.floor(seconds / 60) % 60)}:${pad(seconds % 60)}`;
    };

    const rows: [string, (p: PeriodStats) => string][] = [
        ["activities", (p) => formatNumber(p.activities, 0)],
        [
            "load_per_activity",
            (p) =>
                formatNumber(p.activities > 0 ? p.load / p.activities : 0, 0),
        ],
        ["total_load", (p) => formatNumber(p.load, 0)],
        ["active_time", (p) => formatHoursMinutesSeconds(p.time)],
        ["active_calories", (p) => formatNumber(p.kcal, 0)],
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
                    <th>{translate("measure")}</th>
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
