import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ExerciseDetails, ExerciseActivity } from "@/utils/backend/models";
import { ExerciseChartPoint, ActivityUtils } from "@/utils/ActivityUtils";
import { useContext, useState } from "react";
import {
    CartesianGrid,
    Legend,
    Line,
    LineChart,
    ResponsiveContainer,
    Tooltip,
    TooltipContentProps,
    XAxis,
    YAxis,
} from "recharts";

type Props = {
    exercise: ExerciseDetails;
    series: Record<string, ExerciseActivity>;
};

type LineKey = "weight" | "reps" | "e1rm" | "relativeWeight";

function ExerciseVolumeTooltip({
    active,
    payload,
    label,
    unilateral,
}: TooltipContentProps & { unilateral: boolean }) {
    const { translate, formatDate, formatNumber, fromKg } =
        useContext(I18nSettingsContext);

    if (!active || !payload || payload.length === 0 || label == null) {
        return null;
    }
    const data = payload[0].payload as ExerciseChartPoint;
    return (
        <div className="chart-tooltip">
            <div>
                <b>{formatDate(data.date)}</b>
            </div>
            <div>
                {translate("weight")}: {formatNumber(fromKg(data.weight), 1)}
            </div>
            <div>
                {translate("repetitions")}:{" "}
                {/* Reps per side, below when the average is odd */}
                {ActivityUtils.formatReps(
                    unilateral ? Math.floor(data.reps / 2) : data.reps,
                    unilateral,
                )}
            </div>
            <div>
                {translate("rm")}: {formatNumber(fromKg(data.e1rm), 0)}
            </div>
            {data.relativeWeight !== null && (
                <div>
                    {translate("relative_weight")}:{" "}
                    {formatNumber(data.relativeWeight, 2)}
                </div>
            )}
        </div>
    );
}

export function ExerciseVolumeChart({ series, exercise }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const [hidden, setHidden] = useState<Set<LineKey>>(new Set());

    const chartData = ActivityUtils.exerciseChartData(
        series,
        exercise.unilateral,
    );
    const anyRelative =
        chartData.find((e) => e.relativeWeight !== null) !== undefined;

    const domain = (values: number[]) => [
        Math.min(...values),
        Math.max(...values),
    ];
    const dateDomain = domain(chartData.map(({ date }) => date));
    const weightDomain = domain(chartData.map(({ weight }) => weight));
    const repsDomain = domain(chartData.map(({ reps }) => reps));
    const e1rmDomain = domain(chartData.map(({ e1rm }) => e1rm));
    const rmDomain = domain(
        chartData
            .map(({ relativeWeight }) => relativeWeight)
            .filter((v) => v !== null),
    );

    const toggle = (key: LineKey) =>
        setHidden((prev) => {
            const next = new Set(prev);
            if (!next.delete(key)) {
                next.add(key);
            }
            return next;
        });

    const lines: {
        key: LineKey;
        name: string;
        color: string;
        dashed?: boolean;
    }[] = [
        {
            key: "weight",
            name: translate("weight"),
            color: "var(--exercise-weight-color)",
        },
        {
            key: "reps",
            name: translate("repetitions"),
            color: "var(--exercise-reps-color)",
        },
        {
            key: "e1rm",
            name: translate("rm"),
            color: "var(--exercise-e1rm-color)",
        },
    ];
    if (anyRelative) {
        lines.push({
            key: "relativeWeight",
            name: translate("relative_weight"),
            color: "var(--exercise-relative-weight-color)",
            dashed: true,
        });
    }

    return (
        <>
            {chartData.length > 1 && (
                <>
                    <div className="chart-container toggle-legend">
                        <ResponsiveContainer width="100%" height="100%">
                            <LineChart
                                data={chartData}
                                margin={{
                                    top: 5,
                                    right: 5,
                                    left: 5,
                                    bottom: 5,
                                }}
                            >
                                <CartesianGrid stroke="transparent" />
                                <XAxis
                                    dataKey="date"
                                    type="number"
                                    domain={dateDomain}
                                    stroke="var(--chart-axis-color)"
                                    tick={false}
                                    height={0}
                                />
                                <YAxis
                                    yAxisId="weight"
                                    stroke="var(--chart-axis-color)"
                                    width={0}
                                    domain={weightDomain}
                                    tick={false}
                                />
                                <YAxis
                                    yAxisId="reps"
                                    stroke="var(--chart-axis-color)"
                                    width={0}
                                    domain={repsDomain}
                                    tick={false}
                                />
                                <YAxis
                                    yAxisId="e1rm"
                                    stroke="var(--chart-axis-color)"
                                    width={0}
                                    domain={e1rmDomain}
                                    tick={false}
                                />
                                {anyRelative && (
                                    <YAxis
                                        yAxisId="relativeWeight"
                                        stroke="var(--chart-axis-color)"
                                        width={0}
                                        domain={rmDomain}
                                        tick={false}
                                    />
                                )}
                                {lines.map(({ key, name, color, dashed }) => (
                                    <Line
                                        key={key}
                                        yAxisId={key}
                                        type="monotone"
                                        name={name}
                                        dataKey={key}
                                        stroke={color}
                                        strokeDasharray={
                                            dashed
                                                ? "var(--exercise-relative-weight-dash)"
                                                : undefined
                                        }
                                        legendType="plainline"
                                        connectNulls
                                        dot={{ fill: color }}
                                        activeDot={{ stroke: "transparent" }}
                                        hide={hidden.has(key)}
                                        isAnimationActive={false}
                                    />
                                ))}
                                <Tooltip
                                    isAnimationActive={false}
                                    content={(props) => (
                                        <ExerciseVolumeTooltip
                                            {...props}
                                            unilateral={exercise.unilateral}
                                        />
                                    )}
                                />
                                <Legend
                                    inactiveColor="var(--chart-muted-color)"

                                    onClick={(entry) =>
                                        toggle(entry.dataKey as LineKey)
                                    }
                                />
                            </LineChart>
                        </ResponsiveContainer>
                    </div>
                    <hr />
                </>
            )}
        </>
    );
}
