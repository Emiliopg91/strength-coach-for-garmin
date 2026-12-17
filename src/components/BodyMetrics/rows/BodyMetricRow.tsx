import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BodyMetricListItem } from "@/utils/backend/models";
import { BodyMetricsUtils } from "@/utils/BodyMetricsUtils";
import { useContext } from "react";

type Props = {
    measure: BodyMetricListItem;
    showFfmi: boolean;
    selectedForCompare: boolean;
    onSelect: (measure: BodyMetricListItem) => void;
    onToggleCompare: (measure: BodyMetricListItem) => void;
};

export function BodyMetricRow({
    measure,
    showFfmi,
    selectedForCompare,
    onSelect,
    onToggleCompare,
}: Props) {
    const { fromKg, getWeightUnit, formatDate, formatNumber, formatPercent } =
        useContext(I18nSettingsContext);
    const { user } = useContext(AppContext);
    const ffmi = BodyMetricsUtils.ffmi(
        measure.weight,
        measure.fatRatio,
        user.height,
    );

    return (
        <tr
            onClick={() => onSelect(measure)}
            onContextMenu={(e) => {
                e.preventDefault();
                onToggleCompare(measure);
            }}
            className={`clickable-row ${selectedForCompare ? "row-compare-selected" : ""}`}
        >
            <td>{formatDate(measure.date)}</td>
            <td className="num">
                {formatNumber(fromKg(measure.weight), 1)} {getWeightUnit()}
            </td>
            <td className="num">{formatPercent(measure.fatRatio / 100, 1)}</td>
            <td className="num">
                {formatNumber(
                    fromKg((measure.fatRatio / 100) * measure.weight),
                    1,
                )}{" "}
                {getWeightUnit()}
            </td>
            <td className="num">
                {formatNumber(fromKg(measure.muscleMass), 1)} {getWeightUnit()}
            </td>
            <td className="num">
                {formatPercent(measure.waterRatio / 100, 1)}
            </td>
            <td className="num">
                {formatNumber(
                    fromKg((measure.waterRatio / 100) * measure.weight),
                    1,
                )}{" "}
                {getWeightUnit()}
            </td>
            {showFfmi && (
                <td className="num">
                    {ffmi == undefined ? "-" : formatNumber(ffmi, 1)}
                </td>
            )}
        </tr>
    );
}
