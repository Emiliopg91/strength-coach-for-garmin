import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ActivityUtils } from "@/utils/ActivityUtils";
import { ActivityStepDto } from "@/utils/backend/models";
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
    hrBreathData: {
        idx: number;
        time: number;
        pos: number;
        hr: number;
        avg: number;
        zone: number;
        set: number | null;
    }[];
    /** Sets of the activity, those `hrBreathData` points to. */
    steps: ActivityStepDto[];
    hrRanges: [number, number, number];
    zonesTimes: number[];
    timerTime: number;
};

function HeartRateTooltip({
    active,
    payload,
    steps,
}: TooltipContentProps & { steps: ActivityStepDto[] }) {
    const { translate, formatDuration, formatNumber } =
        useContext(I18nSettingsContext);
    const { exerciseName } = useContext(AppContext);

    if (!active || !payload || payload.length === 0) {
        return null;
    }
    const data = payload[0].payload as {
        time: number;
        hr: number;
        set: number | null;
    };
    const step = data.set !== null ? steps[data.set] : undefined;
    // The exercise, or the kind of the steps without one, as the sets table names them
    const stepName =
        step &&
        (step.exCat !== null
            ? exerciseName(step.exCat, step.exId)
            : translate("step_type_" + step.kind.toLowerCase()));
    return (
        <div className="chart-tooltip">
            <div>
                <b>{formatDuration(data.time)}</b>
            </div>
            {stepName && <div>{stepName}</div>}
            <div>
                {translate("heart_rate")}: {formatNumber(data.hr, 0)}
            </div>
        </div>
    );
}

export function ActivityHeartRateChart({
    hrBreathData,
    steps,
    hrRanges,
    zonesTimes,
    timerTime,
}: Props) {
    const { translate, formatDuration, formatPercent } =
        useContext(I18nSettingsContext);

    // Two stops per run of the same zone, not per sample: there can be thousands of samples. Placed
    // by position, as the x axis, since samples aren't evenly spaced
    const first = hrBreathData[0].pos;
    const span = hrBreathData[hrBreathData.length - 1].pos - first || 1;
    const toOffset = (idx: number) => {
        const sample = hrBreathData[Math.min(idx, hrBreathData.length - 1)];
        return `${((sample.pos - first) / span) * 100}%`;
    };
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
                    <XAxis
                        dataKey="pos"
                        type="number"
                        domain={["dataMin", "dataMax"]}
                        tick={false}
                    />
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
                            <HeartRateTooltip {...props} steps={steps} />
                        )}
                    />
                </AreaChart>
            </ResponsiveContainer>
        </div>
    );
}
