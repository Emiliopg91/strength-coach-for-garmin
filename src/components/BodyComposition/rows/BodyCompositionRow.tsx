import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BodyCompositionItem } from "@/utils/backend/models";
import { BodyCompositionUtils } from "@/utils/BodyCompositionUtils";
import { openableRow } from "@/utils/RowUtils";
import { useContext } from "react";

type Props = {
    entry: BodyCompositionItem;
    showFfmi: boolean;
    selectedForCompare: boolean;
    onSelect: (entry: BodyCompositionItem) => void;
    onToggleCompare: (entry: BodyCompositionItem) => void;
};

export function BodyCompositionRow({
    entry,
    showFfmi,
    selectedForCompare,
    onSelect,
    onToggleCompare,
}: Props) {
    const { fromKg, getWeightUnit, formatDate, formatNumber, formatPercent } =
        useContext(I18nSettingsContext);
    const { user } = useContext(AppContext);
    const ffmi = BodyCompositionUtils.ffmi(
        entry.weight,
        entry.fatRatio,
        user.height,
    );

    return (
        <tr
            {...openableRow(() => onSelect(entry))}
            onContextMenu={(e) => {
                e.preventDefault();
                onToggleCompare(entry);
            }}
            className={`clickable-row ${selectedForCompare ? "row-compare-selected" : ""}`}
        >
            <td>{formatDate(entry.date)}</td>
            <td className="num">
                {formatNumber(fromKg(entry.weight), 1)} {getWeightUnit()}
            </td>
            <td className="num">{formatPercent(entry.fatRatio / 100, 1)}</td>
            <td className="num">
                {formatNumber(fromKg((entry.fatRatio / 100) * entry.weight), 1)}{" "}
                {getWeightUnit()}
            </td>
            <td className="num">
                {formatNumber(fromKg(entry.muscleMass), 1)} {getWeightUnit()}
            </td>
            <td className="num">{formatPercent(entry.waterRatio / 100, 1)}</td>
            <td className="num">
                {formatNumber(
                    fromKg((entry.waterRatio / 100) * entry.weight),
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
