import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ExerciseActivity } from "@/utils/backend/models";
import { ActivityUtils, RepsWeightPoint } from "@/utils/ActivityUtils";
import { useContext } from "react";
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
    series: Record<string, ExerciseActivity>;
    unilateral: boolean;
};

function ExerciseRepsTooltip({
    active,
    payload,
    unilateral,
}: TooltipContentProps & { unilateral: boolean }) {
    const { translate, formatDate, formatNumber, fromKg, getWeightUnit } =
        useContext(I18nSettingsContext);

    if (!active || !payload || payload.length === 0) {
        return null;
    }
    const { reps, estimate, recent, previous } = payload[0]
        .payload as RepsWeightPoint;
    const formatWeight = (kg: number) =>
        `${formatNumber(fromKg(kg), 1)} ${getWeightUnit()}`;
    return (
        <div className="chart-tooltip">
            <div>
                <b>
                    {translate("repetitions")}:{" "}
                    {ActivityUtils.formatReps(reps, unilateral)}
                </b>
            </div>
            <div>
                {translate("estimated_weight")}: {formatWeight(estimate)}
            </div>
            {recent && (
                <div>
                    {translate("best_set")}: {formatWeight(recent.weight)} (
                    {formatDate(recent.date)})
                </div>
            )}
            {previous && (
                <div>
                    {translate("previous_best_set")}:{" "}
                    {formatWeight(previous.weight)} ({formatDate(previous.date)}
                    )
                </div>
            )}
        </div>
    );
}

/** Weight estimated for each number of reps, with the heaviest sets performed on top. */
export function ExerciseRepsChart({ series, unilateral }: Props) {
    const { translate, fromKg } = useContext(I18nSettingsContext);

    const points = ActivityUtils.repsWeightCurve(series, unilateral);
    if (points.length === 0) {
        return null;
    }

    const minReps = points[0].reps;
    const maxReps = points[points.length - 1].reps;
    const tickStep = maxReps > 20 ? 10 : 5;
    const ticks = [minReps];
    for (let reps = tickStep; reps <= maxReps; reps += tickStep) {
        ticks.push(reps);
    }

    // From the estimated 1RM down to the weight estimated for 20 reps
    const estimateAt = (reps: number) =>
        fromKg(points.find((p) => p.reps === reps)?.estimate ?? 0);
    const yTicks = [estimateAt(20), estimateAt(1)];

    const sets = [
        {
            key: "recent",
            name: translate("best_set"),
            color: "var(--reps-recent-color)",
            weight: (p: RepsWeightPoint) => p.recent?.weight,
        },
        {
            key: "previous",
            name: translate("previous_best_set"),
            color: "var(--reps-previous-color)",
            weight: (p: RepsWeightPoint) => p.previous?.weight,
        },
    ].filter(({ weight }) => points.some((p) => weight(p) !== undefined));

    return (
        <>
            <div className="chart-container">
                <ResponsiveContainer width="100%" height="100%">
                    <LineChart
                        data={points}
                        margin={{ top: 10, right: 10, left: 5, bottom: 5 }}
                    >
                        <CartesianGrid
                            stroke="var(--chart-grid-color)"
                            strokeDasharray="var(--chart-grid-dash)"
                        />
                        <XAxis
                            dataKey="reps"
                            type="number"
                            domain={[minReps, maxReps]}
                            ticks={ticks}
                            stroke="var(--chart-axis-color)"
                            height={20}
                            tickFormatter={(reps: number) =>
                                ActivityUtils.formatReps(reps, unilateral)
                            }
                        />
                        <YAxis
                            stroke="var(--chart-axis-color)"
                            width={0}
                            domain={[yTicks[0] * 0.95, yTicks[1]]}
                            ticks={[]}
                            // Both ticks sit on the edges, which the default interval hides
                            interval={0}
                        />
                        <Line
                            type="monotone"
                            name={translate("estimated_weight")}
                            dataKey={({ estimate }: RepsWeightPoint) =>
                                fromKg(estimate)
                            }
                            stroke="var(--reps-estimate-color)"
                            legendType="plainline"
                            dot={false}
                            activeDot={false}
                            isAnimationActive={false}
                        />
                        {/* Only the dots: there is nothing to read between two sets */}
                        {sets.map(({ key, name, color, weight }) => (
                            <Line
                                key={key}
                                name={name}
                                dataKey={(p: RepsWeightPoint) => {
                                    const kg = weight(p);
                                    return kg === undefined ? null : fromKg(kg);
                                }}
                                stroke={color}
                                strokeWidth={0}
                                legendType="circle"
                                dot={{
                                    fill: color,
                                    className: "reps-chart-dot",
                                }}
                                activeDot={{
                                    className: "reps-chart-dot active",
                                }}
                                isAnimationActive={false}
                            />
                        ))}
                        <Tooltip
                            isAnimationActive={false}
                            content={(props) => (
                                <ExerciseRepsTooltip
                                    {...props}
                                    unilateral={unilateral}
                                />
                            )}
                        />
                        <Legend />
                    </LineChart>
                </ResponsiveContainer>
            </div>
            <hr />
        </>
    );
}
