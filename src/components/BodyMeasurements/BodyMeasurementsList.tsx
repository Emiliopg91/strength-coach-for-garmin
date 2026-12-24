import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { useBackendList } from "@/hooks/useBackendList";
import { BackendClient } from "@/utils/backend/client";
import { BackendListener } from "@/utils/backend/listener";
import { BodyMeasurementsItem } from "@/utils/backend/models";
import { TrendLegend, Trend } from "@/components/Charts/TrendLegend";
import {
    BodyMeasurementsUtils,
    MEASUREMENTS,
} from "@/utils/BodyMeasurementsUtils";
import { Button } from "@mui/material";
import { openableRow } from "@/utils/RowUtils";
import { useContext, useState } from "react";
import { BodyMeasurementsChart } from "./charts/BodyMeasurementsChart";
import { BodyMeasurementsCompareModal } from "./modals/BodyMeasurementsCompareModal";
import { BodyMeasurementsDetailsModal } from "./modals/BodyMeasurementsDetailsModal";
import { BodyMeasurementsEditModal } from "./modals/BodyMeasurementsEditModal";
import "@/styles/BodyMeasurements/BodyMeasurements.css";

/** Most entries compared at once. */
const MAX_COMPARED = 3;

export function BodyMeasurementsList() {
    const { translate, formatDate, formatNumber } =
        useContext(I18nSettingsContext);

    const [entries, , refreshList, loaded, refreshQuietly] = useBackendList(
        BackendClient.getBodyMeasurements,
        [],
    );
    // The assistant may have recorded some
    useBackendEvent<void>(BackendListener.onDataChanged, refreshQuietly);

    const [details, setDetails] = useState<BodyMeasurementsItem>();
    // The entry being edited, or "new"
    const [editing, setEditing] = useState<BodyMeasurementsItem | "new">();
    const [comparing, setComparing] = useState(false);
    const [selected, setSelected] = useState<number[]>([]);
    // Oldest first; a selected entry may have been deleted since
    const toCompare = entries
        .filter(({ date }) => selected.includes(date))
        .toReversed();

    const toggleSelect = (date: number) => {
        const current = toCompare.map((entry) => entry.date);
        if (current.includes(date)) {
            setSelected(current.filter((d) => d != date));
        } else if (current.length < MAX_COMPARED) {
            setSelected([...current, date]);
        }
    };

    const oldestFirst = entries.toReversed();
    const trends = MEASUREMENTS.flatMap(({ key, label, color }): Trend[] => {
        const value = entries.find((entry) => entry[key] != null)?.[key];
        return value == null
            ? []
            : [
                  {
                      key,
                      label: translate(label),
                      color,
                      value,
                      change: BodyMeasurementsUtils.change(oldestFirst, key),
                      unit: "cm",
                  },
              ];
    });

    // Nothing until the entries arrive, so it doesn't say there are none meanwhile
    if (!loaded) {
        return null;
    }

    return (
        <>
            <div className="list-header">
                {trends.length > 0 && (
                    <TrendLegend
                        trends={trends}
                        since={entries[entries.length - 1].date}
                    />
                )}
                <div className="list-actions">
                    {toCompare.length >= 2 && (
                        <Button
                            variant="outlined"
                            onClick={() => setComparing(true)}
                        >
                            {translate("compare")}
                        </Button>
                    )}
                    <Button
                        variant="contained"
                        onClick={() => setEditing("new")}
                    >
                        {translate("add_entry")}
                    </Button>
                </div>
            </div>
            {entries.length == 0 ? (
                <div className="list-layer body-measurement-empty">
                    <h3>{translate("no_body_measurements")}</h3>
                    <p>{translate("no_body_measurements_hint")}</p>
                </div>
            ) : (
                <div className="list-layer">
                    {entries.length > 1 && (
                        <BodyMeasurementsChart entries={entries} />
                    )}

                    <table>
                        <thead>
                            <tr>
                                <th>{translate("date")}</th>
                                {MEASUREMENTS.map(({ key, label }) => (
                                    <th key={key} className="num">
                                        {translate(label)}
                                    </th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            {entries.map((entry) => (
                                <tr
                                    key={entry.date}
                                    {...openableRow(() => setDetails(entry))}
                                    onContextMenu={(e) => {
                                        e.preventDefault();
                                        toggleSelect(entry.date);
                                    }}
                                    className={`clickable-row ${toCompare.includes(entry) ? "row-compare-selected" : ""}`}
                                >
                                    <td>{formatDate(entry.date)}</td>
                                    {MEASUREMENTS.map(({ key }) => (
                                        <td key={key} className="num">
                                            {entry[key] == null
                                                ? "-"
                                                : `${formatNumber(entry[key], 1)} cm`}
                                        </td>
                                    ))}
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            {details && (
                <BodyMeasurementsDetailsModal
                    entry={details}
                    onClose={() => setDetails(undefined)}
                    onEdit={() => {
                        setEditing(details);
                        setDetails(undefined);
                    }}
                    onDeleted={refreshList}
                />
            )}
            {editing && (
                <BodyMeasurementsEditModal
                    entries={entries}
                    entry={editing == "new" ? undefined : editing}
                    onClose={() => setEditing(undefined)}
                    onSaved={refreshList}
                />
            )}
            {comparing && toCompare.length >= 2 && (
                <BodyMeasurementsCompareModal
                    entries={toCompare}
                    onClose={() => setComparing(false)}
                />
            )}
        </>
    );
}
