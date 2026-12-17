import { JSX, useContext } from "react";
import PageContent from "../layout/PageContent";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BodyMetricListItem } from "@/utils/backend/models";
import { BodyMetricsUtils } from "@/utils/BodyMetricsUtils";

type Props = {
    bodyMetrics: BodyMetricListItem[];
    /** Of the user, in cm, for the FFMI */
    height: number | null;
};

export default function BodySection({
    bodyMetrics,
    height,
}: Props): JSX.Element {
    const {
        translate,
        formatDate,
        formatNumber,
        fromKg,
        formatPercent,
        getWeightUnit,
    } = useContext(I18nSettingsContext);

    const showFfmi = bodyMetrics.some(
        ({ weight, fatRatio }) =>
            BodyMetricsUtils.ffmi(weight, fatRatio, height) != undefined,
    );

    const ffmiText = (measure: BodyMetricListItem) => {
        const ffmi = BodyMetricsUtils.ffmi(
            measure.weight,
            measure.fatRatio,
            height,
        );
        return ffmi == undefined ? "-" : formatNumber(ffmi, 1);
    };

    return (
        <>
            {bodyMetrics.length > 0 && (
                <PageContent>
                    <h2>{translate("body_composition")}</h2>
                    <div className="section-container">
                        <div className="report-table">
                            <table>
                                <thead>
                                    <tr>
                                        <th>{translate("date")}</th>
                                        <th className="num">
                                            {translate("weight")}
                                        </th>
                                        <th className="num">
                                            {translate("fat_ratio")}
                                        </th>
                                        <th className="num">
                                            {translate("fat_mass")}
                                        </th>
                                        <th className="num">
                                            {translate("muscle_mass")}
                                        </th>
                                        <th className="num">
                                            {translate("water_ratio")}
                                        </th>
                                        <th className="num">
                                            {translate("water_mass")}
                                        </th>
                                        {showFfmi && (
                                            <th className="num">
                                                {translate("ffmi")}
                                            </th>
                                        )}
                                    </tr>
                                </thead>
                                <tbody>
                                    {bodyMetrics.map((measure) => (
                                        <tr key={measure.date}>
                                            <td>{formatDate(measure.date)}</td>
                                            <td className="num">
                                                {formatNumber(
                                                    fromKg(measure.weight),
                                                    1,
                                                )}{" "}
                                                {getWeightUnit()}
                                            </td>
                                            <td className="num">
                                                {formatPercent(
                                                    measure.fatRatio / 100,
                                                    1,
                                                )}
                                            </td>
                                            <td className="num">
                                                {formatNumber(
                                                    fromKg(
                                                        (measure.fatRatio /
                                                            100) *
                                                            measure.weight,
                                                    ),
                                                    1,
                                                )}{" "}
                                                {getWeightUnit()}
                                            </td>
                                            <td className="num">
                                                {formatNumber(
                                                    fromKg(measure.muscleMass),
                                                    1,
                                                )}{" "}
                                                {getWeightUnit()}
                                            </td>
                                            <td className="num">
                                                {formatPercent(
                                                    measure.waterRatio / 100,
                                                    1,
                                                )}
                                            </td>
                                            <td className="num">
                                                {formatNumber(
                                                    fromKg(
                                                        (measure.waterRatio /
                                                            100) *
                                                            measure.weight,
                                                    ),
                                                    1,
                                                )}{" "}
                                                {getWeightUnit()}
                                            </td>
                                            {showFfmi && (
                                                <td className="num">
                                                    {ffmiText(measure)}
                                                </td>
                                            )}
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    </div>
                </PageContent>
            )}
        </>
    );
}
