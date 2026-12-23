import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BodyMeasurementsItem } from "@/utils/backend/models";
import { MEASUREMENTS } from "@/utils/BodyMeasurementsUtils";
import { useContext } from "react";
import {
    Legend,
    Line,
    LineChart,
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
    const entry = payload[0].payload as BodyMeasurementsItem;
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

/** A line per measurement, each on its own axis so their changes show whatever their size. */
export function BodyMeasurementsChart({ entries }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const measured = MEASUREMENTS.filter(({ key }) =>
        entries.some((entry) => entry[key] != null),
    );

    return (
        <div className="chart-container">
            <ResponsiveContainer width="100%" height="100%">
                <LineChart
                    data={entries.toReversed()}
                    margin={{ top: 5, right: 15, left: 5, bottom: 5 }}
                >
                    <XAxis
                        dataKey="date"
                        type="number"
                        domain={["dataMin", "dataMax"]}
                        stroke="var(--chart-axis-color)"
                        tick={false}
                        height={0}
                    />
                    {measured.map(({ key }) => (
                        <YAxis
                            key={key}
                            yAxisId={key}
                            width={0}
                            domain={["dataMin - 1", "dataMax + 1"]}
                            tick={false}
                        />
                    ))}
                    {measured.map(({ key, label, color }) => (
                        <Line
                            key={key}
                            yAxisId={key}
                            name={translate(label)}
                            type="monotone"
                            dataKey={key}
                            stroke={`var(${color})`}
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
                    <Legend />
                </LineChart>
            </ResponsiveContainer>
        </div>
    );
}
