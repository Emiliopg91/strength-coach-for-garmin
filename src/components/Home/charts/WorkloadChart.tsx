import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ActivityUtils, LoadZone, WorkoutLoad } from "@/utils/ActivityUtils";
import { useContext } from "react";
import {
    Area,
    ComposedChart,
    Line,
    ResponsiveContainer,
    Tooltip,
    TooltipContentProps,
    useXAxisScale,
    useYAxisScale,
    XAxis,
    YAxis,
} from "recharts";
import "@/styles/Home/Home.css";

const Y_AXIS = "left";

const zoneOf = (p: WorkoutLoad): LoadZone =>
    ActivityUtils.loadZone(p.current, p.lower, p.lower + p.upper);

/** Acute load line and its dots, colored by their zone: filled in range, hollow out of it. */
function ZoneLine({ workload }: { workload: WorkoutLoad[] }) {
    const { translate } = useContext(I18nSettingsContext);
    const xScale = useXAxisScale();
    const yScale = useYAxisScale(Y_AXIS);
    if (!xScale || !yScale) {
        return null;
    }

    const first = workload[0];
    const last = workload[workload.length - 1];

    return (
        <g>
            <text
                className="load-range-label"
                x={xScale(first.date)}
                y={yScale(first.lower + first.upper)}
            >
                {translate("target_range")}
            </text>
            {ActivityUtils.loadSegments(workload).map((s, i) => (
                <line
                    key={i}
                    className={`load-line load-zone-${s.zone}`}
                    x1={xScale(s.x0)}
                    y1={yScale(s.y0)}
                    x2={xScale(s.x1)}
                    y2={yScale(s.y1)}
                />
            ))}
            {workload.map((p) => (
                <circle
                    key={p.date}
                    className={`load-dot load-zone-${zoneOf(p)} ${p === last ? "today" : ""}`}
                    cx={xScale(p.date)}
                    cy={yScale(p.current)}
                />
            ))}
        </g>
    );
}

function WorkloadTooltip({ active, payload, label }: TooltipContentProps) {
    const { translate, formatDate, formatNumber } =
        useContext(I18nSettingsContext);

    if (!active || !payload || payload.length === 0 || label == null) {
        return null;
    }
    const data = payload[0].payload as WorkoutLoad;
    return (
        <div className="chart-tooltip">
            <div>
                <b>{formatDate(data.date / 1000)}</b>
            </div>
            <div>
                {translate("upper_threshold")}:{" "}
                {formatNumber(data.lower + data.upper, 0)}
            </div>
            <div>
                {translate("workload")}: {formatNumber(data.current, 0)}
            </div>
            <div>
                {translate("lower_threshold")}: {formatNumber(data.lower, 0)}
            </div>
            {data.reference > 0 && (
                <div>
                    {translate("load_ratio")}:{" "}
                    {/* Truncated to one decimal, as Garmin shows it */}
                    {formatNumber(
                        Math.floor((data.current / data.reference) * 10) / 10,
                        1,
                    )}
                </div>
            )}
        </div>
    );
}

type Props = {
    workload: WorkoutLoad[];
};

/** Acute load of the last days against its optimal range and its chronic baseline, with its legend. */
export function WorkloadChart({ workload }: Props) {
    const { translate } = useContext(I18nSettingsContext);

    const title = translate("training_load_last_days", [
        String(ActivityUtils.CHRONIC_DAYS),
    ]);
    // Without activities in the period there is no load to draw
    if (workload.length === 0) {
        return (
            <>
                <div className="home-section-header">
                    <h2>{title}</h2>
                </div>
                <div className="workload-chart home-empty">
                    {translate("no_load_data")}
                </div>
            </>
        );
    }

    const first = workload[0].date;
    const last = workload[workload.length - 1].date;

    // Y axis spans just the load line and the optimal range
    const yMin = Math.min(...workload.map((p) => Math.min(p.current, p.lower)));
    const yMax = Math.max(
        ...workload.map((p) => Math.max(p.current, p.lower + p.upper)),
    );
    const yDomain = yMax > yMin ? [yMin, yMax] : [yMin, yMin + 1];

    // Mark of each legend entry: filled dot in range, hollow out of it, dashes for the baseline
    const legend: [string, string][] = [
        ["in_range", "legend-dot load-zone-optimal"],
        ["below_range", "legend-dot hollow load-zone-below"],
        ["above_range", "legend-dot hollow load-zone-above"],
        ["baseline", "legend-dash"],
    ];

    return (
        <>
            <div className="home-section-header">
                <h2>{title}</h2>
                <div className="home-legend">
                    {legend.map(([key, className]) => (
                        <span key={key}>
                            <span className={className} />
                            {translate(key)}
                        </span>
                    ))}
                </div>
            </div>
            <div className="workload-chart">
                <ResponsiveContainer width="100%" height="100%">
                    <ComposedChart
                        data={workload}
                        margin={{ top: 10, right: 10, bottom: 10, left: 10 }}
                    >
                        <XAxis
                            dataKey="date"
                            type="number"
                            domain={[first, last]}
                            tick={false}
                            axisLine={false}
                            tickLine={false}
                            height={0}
                        />
                        <YAxis
                            yAxisId={Y_AXIS}
                            width={0}
                            domain={yDomain}
                            // Otherwise the stacked band would stretch the axis down to 0
                            allowDataOverflow
                            tick={false}
                            axisLine={false}
                        />
                        {/* Straight band edges, so the line changes color right where it crosses them */}
                        <Area
                            yAxisId={Y_AXIS}
                            dataKey="lower"
                            stackId="1"
                            stroke="none"
                            type="linear"
                            legendType="none"
                            fill="transparent"
                            dot={false}
                            isAnimationActive={false}
                            activeDot={false}
                        />
                        <Area
                            yAxisId={Y_AXIS}
                            dataKey="upper"
                            stackId="1"
                            stroke="none"
                            type="linear"
                            fill="var(--load-band-color)"
                            fillOpacity={1}
                            legendType="none"
                            dot={false}
                            isAnimationActive={false}
                            activeDot={false}
                        />
                        <Line
                            yAxisId={Y_AXIS}
                            type="monotone"
                            legendType="none"
                            dataKey="reference"
                            stroke="var(--load-baseline-color)"
                            strokeDasharray="var(--load-baseline-dash)"
                            dot={false}
                            isAnimationActive={false}
                            activeDot={false}
                        />
                        <ZoneLine workload={workload} />
                        <Tooltip
                            isAnimationActive={false}
                            content={(props) => <WorkloadTooltip {...props} />}
                        />
                    </ComposedChart>
                </ResponsiveContainer>
            </div>
        </>
    );
}
