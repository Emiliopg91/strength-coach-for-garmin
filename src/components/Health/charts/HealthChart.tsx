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
    AxisDomain,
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
    calories: "calories",
};

const PERIOD_LABELS: Record<HealthChartPeriod, string> = {
    daily: "health_period_daily",
    weekly: "health_period_weekly",
    monthly: "health_period_monthly",
};

/** A line or bars of a view: its value in the points, label, color and axis. */
type Series = {
    key: keyof HealthChartPoint;
    /** The same in every chart, or one for each period */
    label: string | Record<HealthChartPeriod, string>;
    color: string;
    /** Values formatted for the tooltip */
    format?: (value: number) => string;
    /** Axis shared with other series of the same unit; its own one without it */
    axis?: string;
    bars?: boolean;
    /** Bars stacked on the others of the same stack */
    stack?: string;
    /** Values with their sign in the tooltip */
    signed?: boolean;
    /** Only in the daily chart */
    daily?: boolean;
};

const labelOf = ({ label }: Series, period: HealthChartPeriod) =>
    typeof label == "string" ? label : label[period];

const yAxisOf = (series: Series) => series.axis ?? series.key;

const SERIES: Record<HealthChartView, Series[]> = {
    hrv: [
        {
            key: "hrv",
            label: "hrv",
            color: "--health-hrv-color",
            axis: "hrv",
        },
        {
            key: "hrvAverage",
            label: {
                daily: "hrv_average_daily",
                weekly: "hrv_average_weekly",
                monthly: "hrv_average_monthly",
            },
            color: "--health-hrv-average-color",
            axis: "hrv",
        },
    ],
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
        {
            key: "steps",
            label: "daily_steps",
            color: "--health-steps-color",
            bars: true,
        },
    ],
    calories: [
        {
            key: "caloriesConsumed",
            label: "consumed_calories",
            color: "--health-calories-consumed-color",
            axis: "kcal",
            bars: true,
        },
        // The burned ones, at rest and by activity, make up the total
        {
            key: "caloriesResting",
            label: "resting_calories",
            color: "--health-calories-resting-color",
            axis: "kcal",
            bars: true,
            stack: "burned",
        },
        {
            key: "caloriesActive",
            label: "active_calories",
            color: "--health-calories-active-color",
            axis: "kcal",
            bars: true,
            stack: "burned",
        },
        {
            key: "calorieBalanceAverage",
            label: "calorie_balance_average",
            color: "--health-calories-average-color",
            // Its own axis: a balance can be negative, the bars start at zero
            signed: true,
            daily: true,
        },
    ],
};

/** The series of `view` the chart of `period` shows. */
const seriesOf = (view: HealthChartView, period: HealthChartPeriod) =>
    SERIES[view].filter((series) => !series.daily || period == "daily");

/** Range of each axis: from zero those of totals, the rest around their values so the changes show */
const DOMAINS: Record<string, AxisDomain> = {
    steps: [0, "dataMax"],
    kcal: [0, "dataMax"],
};
const DEFAULT_DOMAIN: AxisDomain = ["dataMin - 5", "dataMax + 5"];

type TooltipProps = TooltipContentProps & {
    view: HealthChartView;
    period: HealthChartPeriod;
};

function ChartTooltip({ active, payload, view, period }: TooltipProps) {
    const { translate, formatDate, formatNumber } =
        useContext(I18nSettingsContext);

    if (!active || !payload || payload.length === 0) {
        return null;
    }
    const point = payload[0].payload as HealthChartPoint;
    const balance = HealthUtils.calorieBalance(point);
    const withSign = (value: number) =>
        `${Math.round(value) > 0 ? "+" : Math.round(value) < 0 ? "−" : ""}${formatNumber(Math.abs(value), 0)}`;
    return (
        <div className="chart-tooltip">
            <div>
                <b>
                    {formatDate(point.date / 1000)}
                    {point.to !== undefined &&
                        ` – ${formatDate(point.to / 1000)}`}
                </b>
            </div>
            {seriesOf(view, period).map((series) => {
                const { key, format, signed } = series;
                const value = point[key] as number | undefined;
                return (
                    value != undefined && (
                        <div key={key}>
                            {translate(labelOf(series, period))}:{" "}
                            {format
                                ? format(value)
                                : signed
                                  ? withSign(value)
                                  : formatNumber(value, 0)}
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
            {view == "calories" && point.caloriesTotal !== undefined && (
                <div>
                    {translate("total_calories")}:{" "}
                    {formatNumber(point.caloriesTotal, 0)}
                </div>
            )}
            {view == "calories" && balance !== undefined && (
                <div>
                    {translate("calorie_balance")}: {withSign(balance)}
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
                        {[...new Set(seriesOf(view, period).map(yAxisOf))].map(
                            (id) => (
                                <YAxis
                                    key={id}
                                    yAxisId={id}
                                    width={0}
                                    tick={false}
                                    domain={DOMAINS[id] ?? DEFAULT_DOMAIN}
                                />
                            ),
                        )}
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
                        {seriesOf(view, period).map((series) => {
                            const { key, color } = series;
                            const name = translate(labelOf(series, period));
                            return series.bars ? (
                                <Bar
                                    key={key}
                                    yAxisId={yAxisOf(series)}
                                    stackId={series.stack}
                                    name={name}
                                    dataKey={key}
                                    fill={`var(${color})`}
                                    isAnimationActive={false}
                                />
                            ) : (
                                <Line
                                    key={key}
                                    yAxisId={yAxisOf(series)}
                                    name={name}
                                    dataKey={key}
                                    type="monotone"
                                    stroke={`var(${color})`}
                                    dot={false}
                                    activeDot={false}
                                    connectNulls
                                    isAnimationActive={false}
                                />
                            );
                        })}
                        <Tooltip
                            isAnimationActive={false}
                            cursor={{ fill: "var(--chart-cursor-color)" }}
                            content={(props) => (
                                <ChartTooltip
                                    {...props}
                                    view={view}
                                    period={period}
                                />
                            )}
                        />
                        <Legend />
                    </ComposedChart>
                </ResponsiveContainer>
            </div>
        </div>
    );
}
