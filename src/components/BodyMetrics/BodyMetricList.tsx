import { BackendClient } from "@/utils/backend/client";
import { useContext, useState } from "react";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { useBackendList } from "@/hooks/useBackendList";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BackendListener } from "@/utils/backend/listener";
import { BodyMetricListItem } from "@/utils/backend/models";
import { BodyMetricsDetailsModal } from "./modals/BodyMetricsDetailsModal";
import { Button } from "@mui/material";
import { BodyMetricsAddModal } from "./modals/BodyMetricsAddModal";
import { BodyMetricsChart } from "./charts/BodyMetricsChart";
import { BodyMetricRow } from "./rows/BodyMetricRow";
import { BodyMetricsCompareModal } from "./modals/BodyMetricsCompareModal";
import { AddBodyMetricMenu } from "./menus/AddBodyMetricMenu";
import "@/styles/BodyMetrics/BodyMetrics.css";

export function BodyMetricList() {
    const { translate } = useContext(I18nSettingsContext);

    const [bodyMetrics, , refreshList] = useBackendList(
        BackendClient.getBodyMeasures,
        [],
    );
    useBackendEvent<void>(BackendListener.onBodyMetricsAdded, refreshList);
    const [addingNew, setAddingNew] = useState(false);
    const [measureDetails, setMeasureDetails] = useState<
        BodyMetricListItem | undefined
    >(undefined);

    const [selected, setSelected] = useState<number[]>([]);
    // A selected entry may have been deleted since
    const toCompare = selected.filter((date) =>
        bodyMetrics.some((entry) => entry.date == date),
    );
    const [comparingActivities, setComparingActivities] = useState<
        BodyMetricListItem[]
    >([]);

    const goToCompare = () => {
        const sorted = toCompare.toSorted((a, b) => a - b);
        const activities = sorted.map((date) =>
            bodyMetrics.find((entry) => entry.date == date)!,
        );
        setComparingActivities(activities);
    };

    const toggleSelect = (metric: BodyMetricListItem) => {
        if (toCompare.includes(metric.date)) {
            setSelected(toCompare.filter((date) => date != metric.date));
        } else {
            if (toCompare.length < 3) {
                setSelected([...toCompare, metric.date]);
            }
        }
    };

    const openModal = (details: BodyMetricListItem) => {
        setMeasureDetails(details);
    };

    return (
        <>
            <div className="list-layer">
                {bodyMetrics.length > 1 && (
                    <BodyMetricsChart metrics={bodyMetrics} />
                )}

                <table>
                    <thead>
                        <tr>
                            <th className="text-center">{translate("date")}</th>
                            <th className="text-center">
                                {translate("weight")}
                            </th>
                            <th className="text-center">
                                {translate("fat_ratio")}
                            </th>
                            <th className="text-center">
                                {translate("fat_mass")}
                            </th>
                            <th className="text-center">
                                {translate("muscle_mass")}
                            </th>
                            <th className="text-center">
                                {translate("water_ratio")}
                            </th>
                            <th className="text-center">
                                {translate("water_mass")}
                            </th>
                            <th className="text-center">{translate("ffmi")}</th>
                        </tr>
                    </thead>
                    <tbody>
                        {bodyMetrics.map((measure, idx) => (
                            <BodyMetricRow
                                key={idx}
                                measure={measure}
                                selectedForCompare={toCompare.includes(
                                    measure.date,
                                )}
                                onSelect={openModal}
                                onToggleCompare={toggleSelect}
                            />
                        ))}
                    </tbody>
                </table>
            </div>

            <div>
                {measureDetails && (
                    <BodyMetricsDetailsModal
                        measures={measureDetails}
                        onClose={() => {
                            setMeasureDetails(undefined);
                        }}
                        onDelete={refreshList}
                    />
                )}
                {addingNew && (
                    <BodyMetricsAddModal
                        onClose={() => {
                            setAddingNew(false);
                            refreshList();
                        }}
                        latest={
                            bodyMetrics.length > 0 ? bodyMetrics[0] : undefined
                        }
                    />
                )}
                {comparingActivities.length >= 2 && (
                    <BodyMetricsCompareModal
                        measures={comparingActivities}
                        onClose={() => setComparingActivities([])}
                    />
                )}
            </div>
            <div className="list-action-bar list-action-bar-row">
                {toCompare.length >= 2 && (
                    <Button
                        variant="contained"
                        className="full-width-button mr-5"
                        onClick={goToCompare}
                    >
                        {translate("compare")}
                    </Button>
                )}
                <AddBodyMetricMenu
                    onAddManually={() => {
                        setAddingNew(true);
                    }}
                    onImported={refreshList}
                />
            </div>
        </>
    );
}
