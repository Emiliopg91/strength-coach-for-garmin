import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useCurrentDay } from "@/hooks/useCurrentDay";
import { ActivityListItem } from "@/utils/backend/models";
import {
    SportsWeek,
    WeeklyMetric,
    weeklyBySport,
} from "@/utils/WeeklySportsUtils";
import { ToggleButton, ToggleButtonGroup } from "@mui/material";
import { usePickerAdapter } from "@mui/x-date-pickers/hooks";
import { useContext, useState } from "react";
import {
    Bar,
    BarChart,
    ResponsiveContainer,
    Tooltip,
    TooltipContentProps,
    XAxis,
    YAxis,
} from "recharts";

const MONTHS = 6;

/** Color of each sport by its rank in the chart, the biggest total first. */
const SPORT_COLORS = [
    "#5c99c5",
    "#5cc58a",
    "#e8a24d",
    "#b07cd8",
    "#ef6c57",
    "#4dc9c9",
    "#d8c84d",
    "#8c8c8c",
];

const colorOf = (rank: number) => SPORT_COLORS[rank % SPORT_COLORS.length];

const METRIC_LABELS: Record<WeeklyMetric, string> = {
    count: "activities",
    time: "time",
    load: "workout_load",
    kcal: "active_calories",
};

type TooltipProps = TooltipContentProps & {
    metric: WeeklyMetric;
    sports: number[];
};

function WeeklyTooltip({ active, payload, metric, sports }: TooltipProps) {
    const { translate, formatDate, formatDuration, formatNumber } =
        useContext(I18nSettingsContext);

    if (!active || !payload || payload.length === 0) {
        return null;
    }
    const week = payload[0].payload as SportsWeek;
    const format = (value: number) =>
        metric === "time" ? formatDuration(value) : formatNumber(value, 0);
    const total = Object.values(week.totals).reduce((a, b) => a + b, 0);

    return (
        <div className="chart-tooltip">
            <div>
                <b>{translate("week_of", [formatDate(week.week / 1000)])}</b>
            </div>
            {sports.map(
                (sport, rank) =>
                    week.totals[sport] > 0 && (
                        <div key={sport}>
                            <span
                                className="sport-dot"
                                style={{ background: colorOf(rank) }}
                            />{" "}
                            {translate("sport_" + sport)}:{" "}
                            {format(week.totals[sport])}
                        </div>
                    ),
            )}
            <div>
                {translate("total")}: {format(total)}
            </div>
        </div>
    );
}

type Props = {
    activities: ActivityListItem[];
};

/** Activities, time, load or calories of each week of the last months, stacked by sport. */
export function ActivitiesWeeklyChart({ activities }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const adapter = usePickerAdapter();
    const currentDay = useCurrentDay();
    const [metric, setMetric] = useState<WeeklyMetric>("count");

    const [weeks, sports] = weeklyBySport(
        activities,
        metric,
        new Date(currentDay),
        MONTHS,
        (date) => adapter.startOfWeek(adapter.startOfDay(date)),
    );

    return (
        <div className="activities-weekly">
            <div className="activities-weekly-header">
                <div className="activities-weekly-legend">
                    {sports.map((sport, rank) => (
                        <span key={sport}>
                            <span
                                className="sport-dot"
                                style={{ background: colorOf(rank) }}
                            />
                            {translate("sport_" + sport)}
                        </span>
                    ))}
                </div>
                <ToggleButtonGroup
                    value={metric}
                    exclusive
                    size="small"
                    onChange={(_, value: WeeklyMetric | null) =>
                        value && setMetric(value)
                    }
                >
                    {(Object.keys(METRIC_LABELS) as WeeklyMetric[]).map(
                        (key) => (
                            <ToggleButton key={key} value={key}>
                                {translate(METRIC_LABELS[key])}
                            </ToggleButton>
                        ),
                    )}
                </ToggleButtonGroup>
            </div>
            <div className="activities-weekly-chart">
                <ResponsiveContainer width="100%" height="100%">
                    <BarChart
                        data={weeks}
                        margin={{ top: 5, right: 5, bottom: 5, left: 5 }}
                    >
                        <XAxis dataKey="week" hide />
                        <YAxis hide />
                        {sports.map((sport, rank) => (
                            <Bar
                                key={sport}
                                dataKey={(week: SportsWeek) =>
                                    week.totals[sport] ?? 0
                                }
                                stackId="sports"
                                fill={colorOf(rank)}
                                isAnimationActive={false}
                            />
                        ))}
                        <Tooltip
                            isAnimationActive={false}
                            cursor={{ fill: "#ffffff10" }}
                            content={(props) => (
                                <WeeklyTooltip
                                    {...props}
                                    metric={metric}
                                    sports={sports}
                                />
                            )}
                        />
                    </BarChart>
                </ResponsiveContainer>
            </div>
        </div>
    );
}
