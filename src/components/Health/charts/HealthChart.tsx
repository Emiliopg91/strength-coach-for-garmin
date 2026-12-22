import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { DailyHealthItem } from "@/utils/backend/models";
import {
    HealthChartPeriod,
    HealthChartPoint,
    HealthChartView,
    HealthUtils,
} from "@/utils/HealthUtils";
import { ToggleButton, ToggleButtonGroup } from "@mui/material";
import { useContext, useState } from "react";
import {
    Area,
    Bar,
    ComposedChart,
    Legend,
    Line,
    ResponsiveContainer,
    Tooltip,
    TooltipContentProps,
    XAxis,
    YAxis,
} from "recharts";

const VIEW_LABELS: Record<HealthChartView, string> = {
    hrv: "hrv",
    sleep: "sleep",
    stress: "stress",
    steps: "daily_steps",
};

const PERIOD_LABELS: Record<HealthChartPeriod, string> = {
    daily: "health_period_daily",
    weekly: "health_period_weekly",
    monthly: "health_period_monthly",
};

/** A line of a view: its value in the points, label, color and own axis. */
type Series = {
    key: keyof HealthChartPoint;
    label: string;
    color: string;
    /** Values formatted for the tooltip */
    format?: (value: number) => string;
};

const SERIES: Record<HealthChartView, Series[]> = {
    hrv: [{ key: "hrv", label: "hrv", color: "--health-hrv-color" }],
    sleep: [
        {
            key: "sleepHours",
            label: "sleep_duration",
            color: "--health-sleep-duration-color",
            format: (hours) => HealthUtils.sleepTime(hours * 3600),
        },
        {
            key: "sleepStress",
            label: "sleep_stress",
            color: "--health-sleep-stress-color",
        },
        {
            key: "sleepScore",
            label: "sleep_score",
            color: "--health-sleep-color",
        },
    ],
    stress: [
        {
            key: "restingHr",
            label: "resting_hr",
            color: "--health-resting-hr-color",
        },
        { key: "stress", label: "stress", color: "--health-stress-color" },
        {
            key: "bodyBatteryAtWake",
            label: "body_battery",
            color: "--health-body-battery-color",
        },
    ],
    steps: [
        { key: "steps", label: "daily_steps", color: "--health-steps-color" },
    ],
};

type TooltipProps = TooltipContentProps & { view: HealthChartView };

function ChartTooltip({ active, payload, view }: TooltipProps) {
    const { translate, formatDate, formatNumber } =
        useContext(I18nSettingsContext);

    if (!active || !payload || payload.length === 0) {
        return null;
    }
    const point = payload[0].payload as HealthChartPoint;
    return (
        <div className="chart-tooltip">
            <div>
                <b>
                    {formatDate(point.date / 1000)}
                    {point.to !== undefined &&
                        ` – ${formatDate(point.to / 1000)}`}
                </b>
            </div>
            {SERIES[view].map(({ key, label, format }) => {
                const value = point[key] as number | undefined;
                return (
                    value != undefined && (
                        <div key={key}>
                            {translate(label)}:{" "}
                            {format ? format(value) : formatNumber(value, 0)}
                        </div>
                    )
                );
            })}
            {view == "hrv" && point.baseline && (
                <div>
                    {translate("hrv_baseline")}: {point.baseline[0]}-
                    {point.baseline[1]}
                </div>
            )}
        </div>
    );
}

type Props = {
    days: DailyHealthItem[];
};

/** Health metrics by days, weeks or months, one view of them at a time. */
export function HealthChart({ days }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const [view, setView] = useState<HealthChartView>("hrv");
    const [period, setPeriod] = useState<HealthChartPeriod>("daily");

    const points = HealthUtils.periodPoints(days, period);

    return (
        <div className="health-chart">
            <div className="health-chart-header">
                <ToggleButtonGroup
                    value={period}
                    exclusive
                    size="small"
                    onChange={(_, value: HealthChartPeriod | null) =>
                        value && setPeriod(value)
                    }
                >
                    {(Object.keys(PERIOD_LABELS) as HealthChartPeriod[]).map(
                        (key) => (
                            <ToggleButton key={key} value={key}>
                                {translate(PERIOD_LABELS[key])}
                            </ToggleButton>
                        ),
                    )}
                </ToggleButtonGroup>
                <ToggleButtonGroup
                    value={view}
                    exclusive
                    size="small"
                    onChange={(_, value: HealthChartView | null) =>
                        value && setView(value)
                    }
                >
                    {(Object.keys(VIEW_LABELS) as HealthChartView[]).map(
                        (key) => (
                            <ToggleButton key={key} value={key}>
                                {translate(VIEW_LABELS[key])}
                            </ToggleButton>
                        ),
                    )}
                </ToggleButtonGroup>
            </div>
            <div className="chart-container">
                <ResponsiveContainer width="100%" height="100%">
                    <ComposedChart
                        data={points}
                        margin={{ top: 5, right: 15, left: 5, bottom: 5 }}
                    >
                        <XAxis
                            dataKey="date"
                            type="number"
                            domain={["dataMin", "dataMax"]}
                            tick={false}
                            height={0}
                            stroke="var(--chart-axis-color)"
                        />
                        {SERIES[view].map(({ key }) => (
                            <YAxis
                                key={key}
                                yAxisId={key}
                                width={0}
                                tick={false}
                                domain={
                                    view == "steps"
                                        ? [0, "dataMax"]
                                        : ["dataMin - 5", "dataMax + 5"]
                                }
                            />
                        ))}
                        {view == "hrv" && (
                            <Area
                                yAxisId="hrv"
                                dataKey="baseline"
                                type="monotone"
                                stroke="none"
                                fill="var(--health-baseline-color)"
                                fillOpacity={1}
                                legendType="none"
                                dot={false}
                                activeDot={false}
                                isAnimationActive={false}
                            />
                        )}
                        {SERIES[view].map(({ key, label, color }) =>
                            view == "steps" ? (
                                <Bar
                                    key={key}
                                    yAxisId={key}
                                    name={translate(label)}
                                    dataKey={key}
                                    fill={`var(${color})`}
                                    isAnimationActive={false}
                                />
                            ) : (
                                <Line
                                    key={key}
                                    yAxisId={key}
                                    name={translate(label)}
                                    dataKey={key}
                                    type="monotone"
                                    stroke={`var(${color})`}
                                    dot={false}
                                    activeDot={false}
                                    connectNulls
                                    isAnimationActive={false}
                                />
                            ),
                        )}
                        <Tooltip
                            isAnimationActive={false}
                            cursor={{ fill: "var(--chart-cursor-color)" }}
                            content={(props) => (
                                <ChartTooltip {...props} view={view} />
                            )}
                        />
                        <Legend />
                    </ComposedChart>
                </ResponsiveContainer>
            </div>
        </div>
    );
}
