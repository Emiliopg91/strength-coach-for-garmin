import { JSX, useContext } from "react";
import PageContent from "../layout/PageContent";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BodyMeasurementsItem } from "@/utils/backend/models";
import {
    BodyMeasurementsUtils,
    MEASUREMENTS,
    MeasurementKey,
} from "@/utils/BodyMeasurementsUtils";

type Props = {
    /** Oldest first */
    measurements: BodyMeasurementsItem[];
};

/** The body measurements of the period, with the change of each one through it. */
export default function MeasurementsSection({
    measurements,
}: Props): JSX.Element {
    const { translate, formatDate, formatNumber } =
        useContext(I18nSettingsContext);

    if (measurements.length === 0) {
        return <></>;
    }

    // Only those measured in the period
    const measured = MEASUREMENTS.filter(({ key }) =>
        measurements.some((entry) => entry[key] != null),
    );
    const changeText = (key: MeasurementKey) => {
        const change = BodyMeasurementsUtils.change(measurements, key);
        return change == undefined
            ? "-"
            : `${change > 0 ? "+" : ""}${formatNumber(change, 1)} cm`;
    };

    return (
        <PageContent>
            <h2>{translate("body_measurements_report")}</h2>
            <div className="section-container">
                <div className="report-table">
                    <table>
                        <thead>
                            <tr>
                                <th>{translate("date")}</th>
                                {measured.map(({ key, label }) => (
                                    <th key={key} className="num">
                                        {translate(label)}
                                    </th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            {measurements.map((entry) => (
                                <tr key={entry.date}>
                                    <td>{formatDate(entry.date)}</td>
                                    {measured.map(({ key }) => (
                                        <td key={key} className="num">
                                            {entry[key] == null
                                                ? "-"
                                                : `${formatNumber(entry[key], 1)} cm`}
                                        </td>
                                    ))}
                                </tr>
                            ))}
                            {measurements.length > 1 && (
                                <tr>
                                    <td>
                                        <b>{translate("measurement_change")}</b>
                                    </td>
                                    {measured.map(({ key }) => (
                                        <td key={key} className="num">
                                            <b>{changeText(key)}</b>
                                        </td>
                                    ))}
                                </tr>
                            )}
                        </tbody>
                    </table>
                </div>
            </div>
        </PageContent>
    );
}
