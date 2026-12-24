import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BodyMeasurementsItem } from "@/utils/backend/models";
import { MeasurementKey, MEASUREMENTS } from "@/utils/BodyMeasurementsUtils";
import { ChartUtils } from "@/utils/ChartUtils";
import { AXIS } from "@/components/Charts/axis";
import { useContext } from "react";
import {
    CartesianGrid,
    Line,
    LineChart,
    ReferenceLine,
    ResponsiveContainer,
    Tooltip,
    TooltipContentProps,
    XAxis,
    YAxis,
} from "recharts";

function ChartTooltip({ active, payload }: TooltipContentProps) {
    const { translate, formatDate, formatNumber } =
        useContext(I18nSettingsContext);

    if (!active || !payload || payload.length === 0) {
        return null;
    }
    const entry = (payload[0].payload as ChartPoint).entry;
    return (
        <div className="chart-tooltip">
            <div>
                <b>{formatDate(entry.date)}</b>
            </div>
            {MEASUREMENTS.map(
                ({ key, label }) =>
                    entry[key] != null && (
                        <div key={key}>
                            {translate(label)}: {formatNumber(entry[key], 1)} cm
                        </div>
                    ),
            )}
        </div>
    );
}

type Props = {
    /** Newest first */
    entries: BodyMeasurementsItem[];
};

/** Change of each measurement, in cm, since the first entry that has it. */
type ChartPoint = Partial<Record<MeasurementKey, number>> & {
    date: number;
    entry: BodyMeasurementsItem;
};

function chartPoints(entries: BodyMeasurementsItem[]): ChartPoint[] {
    const first: Partial<Record<MeasurementKey, number>> = {};
    return entries.toReversed().map((entry) => {
        const point: ChartPoint = { date: entry.date, entry };
        for (const { key } of MEASUREMENTS) {
            const value = entry[key];
            if (value != null) {
                first[key] ??= value;
                point[key] = value - first[key];
            }
        }
        return point;
    });
}

/**
 * A line per measurement with its change since the first entry: all on the same scale whatever their
 * size, unlike their values. The legend goes apart, in `TrendLegend`.
 */
export function BodyMeasurementsChart({ entries }: Props) {
    const { formatShortMonth, formatNumber } = useContext(I18nSettingsContext);
    const points = chartPoints(entries);
    const measured = MEASUREMENTS.filter(({ key }) =>
        entries.some((entry) => entry[key] != null),
    );

    return (
        <div className="chart-container">
            <ResponsiveContainer width="100%" height="100%">
                <LineChart
                    data={points}
                    margin={{ top: 10, right: 15, left: 5, bottom: 0 }}
                >
                    <CartesianGrid
                        vertical={false}
                        stroke="var(--chart-grid-color)"
                    />
                    <XAxis
                        dataKey="date"
                        type="number"
                        domain={["dataMin", "dataMax"]}
                        ticks={ChartUtils.monthTicks(
                            points[0].date,
                            points[points.length - 1].date,
                        )}
                        tickFormatter={formatShortMonth}
                        height={22}
                        {...AXIS}
                    />
                    <YAxis
                        width={52}
                        allowDecimals={false}
                        tickFormatter={(change: number) =>
                            `${change > 0 ? "+" : change < 0 ? "−" : ""}${formatNumber(Math.abs(change), 1, 0)} cm`
                        }
                        {...AXIS}
                    />
                    <ReferenceLine y={0} stroke="var(--chart-muted-color)" />
                    {measured.map(({ key, label, color }) => (
                        <Line
                            key={key}
                            name={label}
                            type="monotone"
                            dataKey={key}
                            stroke={`var(${color})`}
                            strokeWidth={2}
                            // One measured a single time has no line
                            dot={{ r: 2, fill: `var(${color})` }}
                            activeDot={false}
                            connectNulls
                            isAnimationActive={false}
                        />
                    ))}
                    <Tooltip
                        isAnimationActive={false}
                        content={(props) => <ChartTooltip {...props} />}
                    />
                </LineChart>
            </ResponsiveContainer>
        </div>
    );
}
