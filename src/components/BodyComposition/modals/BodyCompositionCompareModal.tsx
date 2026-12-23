import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BodyCompositionItem } from "@/utils/backend/models";
import { BodyCompositionUtils } from "@/utils/BodyCompositionUtils";
import { useContext } from "react";
import { MetricCompareRow } from "../rows/MetricCompareRow";
import { Modal } from "@/components/Dialogs/Modal";

type Props = {
    entries: BodyCompositionItem[];
    onClose: () => void;
};

export function BodyCompositionCompareModal({ entries, onClose }: Props) {
    const {
        translate,
        fromKg,
        getWeightUnit,
        formatDate,
        formatNumber,
        formatPercent,
    } = useContext(I18nSettingsContext);
    const { user } = useContext(AppContext);

    return (
        <Modal
            onClose={onClose}
            header={<span>{translate("composition_comparison")}</span>}
            body={
                <table id="workout-details-table">
                    <colgroup>
                        <col className="col-200" />
                        <col className="col-150" />
                        <col className="col-150" />
                        <col />
                    </colgroup>
                    <thead>
                        <tr>
                            <td className="divider-bottom-white"></td>
                            {entries.map((entry, idx) => (
                                <td
                                    key={"entry-" + idx}
                                    className="divider-bottom-white num"
                                >
                                    <b>{formatDate(entry.date)}</b>
                                </td>
                            ))}
                        </tr>
                    </thead>
                    <tbody>
                        <MetricCompareRow
                            label={translate("weight")}
                            entries={entries}
                            render={(entry) => (
                                <>
                                    {formatNumber(fromKg(entry.weight), 1)}{" "}
                                    {getWeightUnit()}
                                </>
                            )}
                        />
                        <MetricCompareRow
                            label={translate("fat_ratio")}
                            entries={entries}
                            render={(entry) =>
                                formatPercent(entry.fatRatio / 100, 1)
                            }
                        />
                        <MetricCompareRow
                            label={translate("fat_mass")}
                            entries={entries}
                            render={(entry) => (
                                <>
                                    {formatNumber(
                                        fromKg(
                                            entry.weight *
                                                (entry.fatRatio / 100),
                                        ),
                                        1,
                                    )}{" "}
                                    {getWeightUnit()}
                                </>
                            )}
                        />
                        <MetricCompareRow
                            label={translate("muscle_mass")}
                            entries={entries}
                            render={(entry) => (
                                <>
                                    {formatNumber(fromKg(entry.muscleMass), 1)}{" "}
                                    {getWeightUnit()}
                                </>
                            )}
                        />
                        <MetricCompareRow
                            label={translate("water_ratio")}
                            entries={entries}
                            render={(entry) =>
                                formatPercent(entry.waterRatio / 100, 1)
                            }
                        />
                        <MetricCompareRow
                            label={translate("water_mass")}
                            entries={entries}
                            render={(entry) => (
                                <>
                                    {formatNumber(
                                        fromKg(
                                            entry.weight *
                                                (entry.waterRatio / 100),
                                        ),
                                        1,
                                    )}{" "}
                                    {getWeightUnit()}
                                </>
                            )}
                        />
                        <MetricCompareRow
                            label={translate("ffmi")}
                            entries={entries}
                            render={(entry) => {
                                const ffmi = BodyCompositionUtils.ffmi(
                                    entry.weight,
                                    entry.fatRatio,
                                    user.height,
                                );
                                return ffmi == undefined
                                    ? "-"
                                    : formatNumber(ffmi, 1);
                            }}
                        />
                    </tbody>
                </table>
            }
        />
    );
}
