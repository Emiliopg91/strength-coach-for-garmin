import { MetricCompareRow } from "@/components/BodyComposition/rows/MetricCompareRow";
import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BodyMeasurementsItem } from "@/utils/backend/models";
import { MEASUREMENTS } from "@/utils/BodyMeasurementsUtils";
import { useContext } from "react";

type Props = {
    /** Oldest first */
    entries: BodyMeasurementsItem[];
    onClose: () => void;
};

export function BodyMeasurementsCompareModal({ entries, onClose }: Props) {
    const { translate, formatDate, formatNumber } =
        useContext(I18nSettingsContext);

    return (
        <Modal
            onClose={onClose}
            header={<span>{translate("measurements_comparison")}</span>}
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
                            {entries.map(({ date }) => (
                                <td
                                    key={date}
                                    className="divider-bottom-white num"
                                >
                                    <b>{formatDate(date)}</b>
                                </td>
                            ))}
                        </tr>
                    </thead>
                    <tbody>
                        {MEASUREMENTS.map(({ key, label }) => (
                            <MetricCompareRow
                                key={key}
                                label={translate(label)}
                                entries={entries}
                                render={(entry) =>
                                    entry[key] == null
                                        ? "-"
                                        : `${formatNumber(entry[key], 1)} cm`
                                }
                            />
                        ))}
                    </tbody>
                </table>
            }
        />
    );
}
