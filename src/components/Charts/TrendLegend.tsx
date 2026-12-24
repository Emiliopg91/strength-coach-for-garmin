import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useContext } from "react";

export type Trend = {
    key: string;
    label: string;
    /** CSS variable of its line. */
    color: string;
    /** Latest value. */
    value: number;
    /** From the first value to the latest one, `undefined` with a single one. */
    change: number | undefined;
    unit: string;
};

type Props = {
    trends: Trend[];
    /** Date of the first values, in seconds. */
    since: number;
};

/** Legend of a chart that also gives the latest value of each line and its change. */
export function TrendLegend({ trends, since }: Props) {
    const { translate, formatDate, formatNumber } =
        useContext(I18nSettingsContext);

    const signed = (change: number) => {
        const amount = formatNumber(Math.abs(change), 1);
        const isZero = amount === formatNumber(0, 1);
        return `${isZero ? "" : change > 0 ? "+" : "−"}${amount}`;
    };

    return (
        <div className="trend-legend">
            {trends.map(({ key, label, color, value, change, unit }) => (
                <span key={key}>
                    <span
                        className="trend-legend-dot"
                        style={{ background: `var(${color})` }}
                    />
                    {label}
                    <b>
                        {formatNumber(value, 1)}
                        {unit && ` ${unit}`}
                    </b>
                    {change !== undefined && (
                        <span className="trend-legend-muted">
                            {signed(change)}
                        </span>
                    )}
                </span>
            ))}
            <span className="trend-legend-muted">
                {translate("change_since", [formatDate(since)])}
            </span>
        </div>
    );
}
