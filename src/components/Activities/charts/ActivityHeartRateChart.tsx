import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ActivityUtils } from "@/utils/ActivityUtils";
import { useContext } from "react";
import {
    Area,
    AreaChart,
    CartesianGrid,
    Legend,
    ReferenceLine,
    ResponsiveContainer,
    Tooltip,
    TooltipContentProps,
    XAxis,
    YAxis,
} from "recharts";

type Props = {
    hrBreathData: { idx: number; hr: number; avg: number; zone: number }[];
    hrRanges: [number, number, number];
    zonesTimes: number[];
    timerTime: number;
};

function HeartRateTooltip({
    active,
    payload,
    timerTime,
    sampleCount,
}: TooltipContentProps & {
    timerTime: number;
    sampleCount: number;
}) {
    const { translate, formatDuration, formatNumber } =
        useContext(I18nSettingsContext);

    if (!active || !payload || payload.length === 0) {
        return null;
    }
    const data = payload[0].payload as { idx: number; hr: number };
    const elapsed = sampleCount > 0 ? (data.idx * timerTime) / sampleCount : 0;
    return (
        <div className="chart-tooltip">
            <div>
                <b>{formatDuration(elapsed)}</b>
            </div>
            <div>
                {translate("heart_rate")}: {formatNumber(data.hr, 0)}
            </div>
        </div>
    );
}

export function ActivityHeartRateChart({
    hrBreathData,
    hrRanges,
    zonesTimes,
    timerTime,
}: Props) {
    const { translate, formatDuration, formatPercent } =
        useContext(I18nSettingsContext);

    // Two stops per run of the same zone, not per sample: there can be thousands of samples
    const toOffset = (idx: number) => `${(idx / hrBreathData.length) * 100}%`;
    const hrGradientStops = ActivityUtils.zoneRuns(hrBreathData).flatMap(
        ({ start, end, zone }) => [
            <stop
                key={`${start}-start`}
                offset={toOffset(start)}
                stopColor={`var(--hr-zone-${zone})`}
            />,
            <stop
                key={`${start}-end`}
                offset={toOffset(end)}
                stopColor={`var(--hr-zone-${zone})`}
            />,
        ],
    );

    return (
        <div className="activity-hr-chart">
            <ResponsiveContainer width="100%" height="100%">
                <AreaChart
                    data={hrBreathData}
                    margin={{ top: 5, right: 5, left: 5, bottom: 5 }}
                >
                    <defs>
                        <linearGradient
                            id="hrColor"
                            x1="0"
                            y1="0"
                            x2="1"
                            y2="0"
                        >
                            {hrGradientStops}
                        </linearGradient>
                    </defs>
                    <Legend
                        position={"top"}
                        content={() => (
                            <div className="text-center">
                                <div className="activity-hr-legend-heading">
                                    {translate("heart_rate")}
                                </div>
                                <div className="activity-hr-legend-zones">
                                    {zonesTimes.map(
                                        (time, zone) =>
                                            time > 0 && (
                                                <span
                                                    key={"zone-" + zone}
                                                    className={`activity-hr-zone activity-hr-zone-${zone + 1}`}
                                                >
                                                    {formatDuration(time) +
                                                        " (" +
                                                        formatPercent(
                                                            time / timerTime,
                                                            0,
                                                        ) +
                                                        ")"}
                                                </span>
                                            ),
                                    )}
                                </div>
                            </div>
                        )}
                    />
                    <CartesianGrid stroke="transparent" />
                    <XAxis dataKey="idx" tick={false} />
                    <YAxis
                        width="auto"
                        domain={[(4 * hrRanges[0]) / 5, hrRanges[2]]}
                        ticks={hrRanges}
                    />
                    {hrRanges.map((val, idx) => {
                        return (
                            <ReferenceLine
                                key={"range-" + idx}
                                y={val}
                                stroke="var(--chart-axis-color)"
                                strokeDasharray="var(--hr-range-dash)"
                            />
                        );
                    })}
                    <Area
                        dataKey="hr"
                        type="monotone"
                        isAnimationActive={false}
                        stroke="url(#hrColor)"
                        fill="url(#hrColor)"
                        fillOpacity={1}
                        activeDot={false}
                    />
                    <Tooltip
                        isAnimationActive={false}
                        content={(props) => (
                            <HeartRateTooltip
                                {...props}
                                timerTime={timerTime}
                                sampleCount={hrBreathData.length}
                            />
                        )}
                    />
                </AreaChart>
            </ResponsiveContainer>
        </div>
    );
}
