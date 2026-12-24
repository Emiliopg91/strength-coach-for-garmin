import { AppContext } from "@/context/AppContext";
import { AXIS } from "@/components/Charts/axis";
import { Trend, TrendLegend } from "@/components/Charts/TrendLegend";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ChartUtils } from "@/utils/ChartUtils";
import { BodyCompositionItem } from "@/utils/backend/models";
import { BodyCompositionUtils } from "@/utils/BodyCompositionUtils";
import { useContext } from "react";
import {
    CartesianGrid,
    Line,
    LineChart,
    ResponsiveContainer,
    Tooltip,
    TooltipContentProps,
    XAxis,
    YAxis,
} from "recharts";

type ChartDataType = {
    date: number;
    fatAvg7: number;
    muscleAvg7: number;
    weightAvg7: number;
    /** Of the averages, without the height of the user */
    ffmiAvg7?: number;
}[];

function ChartTooltip({ active, payload, label }: TooltipContentProps) {
    const {
        translate,
        fromKg,
        getWeightUnit,
        formatDate,
        formatNumber,
        formatPercent,
    } = useContext(I18nSettingsContext);

    if (!active || !payload || payload.length === 0 || label == null) {
        return null;
    }
    const data = payload[0].payload as ChartDataType[number];
    return (
        <div className="chart-tooltip">
            <div>
                <b>{formatDate(data.date / 1000)}</b>
            </div>
            <div>
                {translate("fat_ratio")}: {formatPercent(data.fatAvg7 / 100, 1)}
            </div>
            <div>
                {translate("weight")}:{" "}
                {formatNumber(fromKg(data.weightAvg7), 1)} {getWeightUnit()}
            </div>
            <div>
                {translate("muscle_mass")}:{" "}
                {formatNumber(fromKg(data.muscleAvg7), 1)} {getWeightUnit()}
            </div>
            {data.ffmiAvg7 != undefined && (
                <div>
                    {translate("ffmi")}: {formatNumber(data.ffmiAvg7, 1)}
                </div>
            )}
        </div>
    );
}

const DAY_MS = 24 * 60 * 60 * 1000;
const SEVEN_DAYS_MS = 7 * DAY_MS;

function toDayStart(ms: number): number {
    const d = new Date(ms);
    d.setHours(0, 0, 0, 0);
    return d.getTime();
}

type ChartModel = {
    chartData: ChartDataType;
    minDate: number;
    maxDate: number;
    minMuscle: number;
    maxMuscle: number;
    minFfmi: number;
    maxFfmi: number;
};

const EMPTY_CHART: ChartModel = {
    chartData: [],
    minDate: 99999,
    maxDate: 0,
    minMuscle: 0,
    maxMuscle: 99999,
    minFfmi: 0,
    maxFfmi: 100,
};

function buildChartModel(
    metrics: BodyCompositionItem[],
    height: number | null,
): ChartModel {
    const data_c = [...metrics];
    data_c.reverse();

    if (data_c.length === 0) {
        return EMPTY_CHART;
    }

    let lMinMuscle = 99999;
    let lMaxMuscle = 0;

    type DailyValue = {
        fat: number;
        muscle: number;
        weight: number;
        count: number;
    };
    const dailyValues = new Map<number, DailyValue>();
    data_c.forEach((data) => {
        lMinMuscle = Math.min(lMinMuscle, data.muscleMass);
        lMaxMuscle = Math.max(lMaxMuscle, data.muscleMass);

        const day = toDayStart(data.date * 1000);
        const entry = dailyValues.get(day) ?? {
            fat: 0,
            muscle: 0,
            weight: 0,
            count: 0,
        };
        entry.fat += data.fatRatio;
        entry.muscle += data.muscleMass;
        entry.weight += data.weight;
        entry.count += 1;
        dailyValues.set(day, entry);
    });

    // Fill gaps between logged days by linearly interpolating between the
    // nearest known days, so every calendar day has a value.
    const knownDays = [...dailyValues.keys()].sort((a, b) => a - b);
    const average = (entry: DailyValue) => ({
        fat: entry.fat / entry.count,
        muscle: entry.muscle / entry.count,
        weight: entry.weight / entry.count,
    });
    const interpolate = (a: number, b: number, frac: number) =>
        a + (b - a) * frac;

    const daily: {
        day: number;
        fat: number;
        muscle: number;
        weight: number;
    }[] = [];
    let k = 0;
    for (
        let day = knownDays[0];
        day <= knownDays[knownDays.length - 1];
        day += DAY_MS
    ) {
        while (k + 1 < knownDays.length && knownDays[k + 1] <= day) {
            k++;
        }
        if (knownDays[k] === day) {
            daily.push({ day, ...average(dailyValues.get(day)!) });
        } else {
            const prev = average(dailyValues.get(knownDays[k])!);
            const next = average(dailyValues.get(knownDays[k + 1])!);
            const frac =
                (day - knownDays[k]) / (knownDays[k + 1] - knownDays[k]);
            daily.push({
                day,
                fat: interpolate(prev.fat, next.fat, frac),
                muscle: interpolate(prev.muscle, next.muscle, frac),
                weight: interpolate(prev.weight, next.weight, frac),
            });
        }
    }

    const newChartData: ChartDataType = [];
    let windowStart = 0;
    for (let i = 0; i < daily.length; i++) {
        const entry = daily[i];
        while (daily[windowStart].day <= entry.day - SEVEN_DAYS_MS) {
            windowStart++;
        }
        let fatSum = 0;
        let muscleSum = 0;
        let weightSum = 0;
        const windowSize = i - windowStart + 1;
        for (let j = windowStart; j <= i; j++) {
            fatSum += daily[j].fat;
            muscleSum += daily[j].muscle;
            weightSum += daily[j].weight;
        }

        const fatAvg7 = fatSum / windowSize;
        const weightAvg7 = weightSum / windowSize;
        newChartData.push({
            date: entry.day,
            fatAvg7,
            muscleAvg7: muscleSum / windowSize,
            weightAvg7,
            ffmiAvg7: BodyCompositionUtils.ffmi(weightAvg7, fatAvg7, height),
        });
    }

    const dates = newChartData.map(({ date }) => date);
    const ffmis = newChartData
        .map(({ ffmiAvg7 }) => ffmiAvg7)
        .filter((ffmi) => ffmi != undefined);
    return {
        chartData: newChartData,
        minDate: Math.min(...dates),
        maxDate: Math.max(...dates),
        minMuscle: lMinMuscle,
        maxMuscle: lMaxMuscle,
        minFfmi: ffmis.length > 0 ? Math.min(...ffmis) : 0,
        maxFfmi: ffmis.length > 0 ? Math.max(...ffmis) : 100,
    };
}

type Props = {
    metrics: BodyCompositionItem[];
};

export function BodyCompositionChart({ metrics }: Props) {
    const { translate, fromKg, getWeightUnit, formatNumber, formatShortMonth } =
        useContext(I18nSettingsContext);
    const { user } = useContext(AppContext);

    const {
        chartData,
        minDate,
        maxDate,
        minMuscle,
        maxMuscle,
        minFfmi,
        maxFfmi,
    } = buildChartModel(metrics, user.height);
    // Only with the height of the user
    const showFfmi = chartData.some((d) => d.ffmiAvg7 != undefined);

    const first = chartData[0];
    const last = chartData[chartData.length - 1];
    const trend = (
        key: string,
        color: string,
        unit: string,
        valueOf: (point: ChartDataType[number]) => number | undefined,
    ): Trend[] => {
        const value = valueOf(last);
        const start = valueOf(first);
        return value == undefined
            ? []
            : [
                  {
                      key,
                      label: translate(key),
                      color,
                      unit,
                      value,
                      change: start == undefined ? undefined : value - start,
                  },
              ];
    };
    const trends = [
        ...trend("weight", "--body-weight-color", getWeightUnit(), (p) =>
            fromKg(p.weightAvg7),
        ),
        ...trend("fat_ratio", "--body-fat-color", "", (p) => p.fatAvg7),
        ...trend("muscle_mass", "--body-muscle-color", getWeightUnit(), (p) =>
            fromKg(p.muscleAvg7),
        ),
        ...trend("ffmi", "--body-ffmi-color", "", (p) => p.ffmiAvg7),
    ];

    return (
        <>
            <TrendLegend trends={trends} since={first.date / 1000} />
            <div className="chart-container">
                <ResponsiveContainer width="100%" height="100%">
                    <LineChart
                        data={chartData}
                        margin={{ top: 10, right: 0, left: 5, bottom: 0 }}
                    >
                        <CartesianGrid
                            vertical={false}
                            stroke="var(--chart-grid-color)"
                            yAxisId="weight"
                        />
                        <XAxis
                            dataKey="date"
                            type="number"
                            domain={[minDate, maxDate]}
                            ticks={ChartUtils.monthTicks(
                                minDate / 1000,
                                maxDate / 1000,
                            ).map((date) => date * 1000)}
                            tickFormatter={(ms: number) =>
                                formatShortMonth(ms / 1000)
                            }
                            height={22}
                            {...AXIS}
                        />
                        {/* In the color of their lines, the only ones with a scale; the legend gives the
                            values of the others */}
                        <YAxis
                            yAxisId="weight"
                            width={52}
                            domain={["auto", "auto"]}
                            tickFormatter={(weight: number) =>
                                `${formatNumber(weight, 1, 0)} ${getWeightUnit()}`
                            }
                            {...AXIS}
                            tick={{
                                ...AXIS.tick,
                                fill: "var(--body-weight-color)",
                            }}
                        />
                        <YAxis
                            yAxisId="fat"
                            orientation="right"
                            width={44}
                            domain={["auto", "auto"]}
                            tickFormatter={(fat: number) =>
                                `${formatNumber(fat, 1, 0)} %`
                            }
                            {...AXIS}
                            tick={{
                                ...AXIS.tick,
                                fill: "var(--body-fat-color)",
                            }}
                        />
                        <YAxis
                            yAxisId="muscle"
                            stroke="var(--chart-axis-color)"
                            width={0}
                            domain={[minMuscle, maxMuscle]}
                            tick={false}
                        />
                        {showFfmi && (
                            <YAxis
                                yAxisId="ffmi"
                                stroke="var(--chart-axis-color)"
                                width={0}
                                domain={[minFfmi, maxFfmi]}
                                tick={false}
                            />
                        )}
                        <Line
                            yAxisId="weight"
                            name={translate("weight")}
                            type="monotone"
                            dataKey={(d: ChartDataType[number]) =>
                                fromKg(d.weightAvg7)
                            }
                            stroke="var(--body-weight-color)"
                            strokeWidth={2}
                            dot={false}
                            activeDot={false}
                            isAnimationActive={false}
                        />
                        <Line
                            yAxisId="muscle"
                            name={translate("muscle_mass")}
                            type="monotone"
                            dataKey="muscleAvg7"
                            stroke="var(--body-muscle-color)"
                            strokeWidth={2}
                            dot={false}
                            activeDot={false}
                            isAnimationActive={false}
                        />
                        <Line
                            yAxisId="fat"
                            name={translate("fat_ratio")}
                            type="monotone"
                            dataKey="fatAvg7"
                            stroke="var(--body-fat-color)"
                            strokeWidth={2}
                            dot={false}
                            activeDot={false}
                            isAnimationActive={false}
                        />
                        {showFfmi && (
                            <Line
                                yAxisId="ffmi"
                                name={translate("ffmi")}
                                type="monotone"
                                dataKey="ffmiAvg7"
                                stroke="var(--body-ffmi-color)"
                                strokeWidth={2}
                                dot={false}
                                activeDot={false}
                                isAnimationActive={false}
                            />
                        )}
                        <Tooltip
                            isAnimationActive={false}
                            content={(props) => <ChartTooltip {...props} />}
                        />
                    </LineChart>
                </ResponsiveContainer>
            </div>
        </>
    );
}
