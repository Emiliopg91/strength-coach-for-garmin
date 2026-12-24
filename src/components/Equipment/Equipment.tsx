import { Modal } from "@/components/Dialogs/Modal";
import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useBackendList } from "@/hooks/useBackendList";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { EquipmentKind, EquipmentUpdate } from "@/utils/backend/models";
import AddIcon from "@mui/icons-material/Add";
import { NavBar } from "@/components/NavBar/NavBar";
import { Button } from "@mui/material";
import { useContext, useState } from "react";
import { ZoneSelector } from "./ZoneSelector";
import { EquipmentRow, hasName } from "./rows/EquipmentRow";
import "@/styles/Equipment/Equipment.css";

type Props = {
    onClose: () => void;
};

const SECTIONS = [
    {
        kind: EquipmentKind.Barbell,
        title: "equipment_barbells",
        weight: "weight",
        count: "equipment_units",
    },
    {
        kind: EquipmentKind.Dumbbell,
        title: "equipment_dumbbells",
        weight: "weight",
        count: "equipment_units",
    },
    {
        kind: EquipmentKind.AdjustableDumbbell,
        title: "equipment_adjustable_dumbbells",
        weight: "equipment_selectable_weights",
        count: "equipment_units",
    },
    {
        kind: EquipmentKind.Plate,
        title: "equipment_plates",
        weight: "weight",
        count: "equipment_units",
    },
    {
        kind: EquipmentKind.Band,
        title: "equipment_bands",
        weight: "equipment_resistance",
        count: "equipment_units",
    },
    {
        kind: EquipmentKind.Ballast,
        title: "equipment_ballast",
        weight: "equipment_ingot_weight",
        count: "equipment_ingots",
    },
];

/** Equipment of each training zone, a tab per kind, each with a button to add more. */
export function Equipment({ onClose }: Props) {
    const { translate, getWeightUnit } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    // Reloaded when the assistant changes the data too
    const { activitiesVersion, reloadUnloadableWorkouts } =
        useContext(AppContext);
    const [equipment, , refresh] = useBackendList(BackendClient.getEquipment, [
        activitiesVersion,
    ]);
    const [zones, , refreshZones, zonesLoaded] = useBackendList(
        BackendClient.getEquipmentZones,
        [activitiesVersion],
    );
    const [zoneId, setZoneId] = useState<number | null>(null);
    // The first one until another is chosen, or once the chosen one is deleted
    const zone = zones.find(({ id }) => id == zoneId) ?? zones[0];
    const [tab, setTab] = useState(0);
    const [adding, setAdding] = useState(false);

    const onChanged = () => {
        refresh();
        reloadUnloadableWorkouts();
    };

    const save = (update: EquipmentUpdate) =>
        withLoading(BackendClient.saveEquipment(update)).then(onChanged);

    const add = (update: EquipmentUpdate) =>
        save(update).then(() => setAdding(false));

    const remove = (id: number) => {
        withLoading(BackendClient.deleteEquipment(id)).then(onChanged);
    };

    const saveZone = (id: number | null, name: string) =>
        withLoading(BackendClient.saveEquipmentZone(id, name)).then((saved) => {
            refreshZones();
            setZoneId(saved);
            setAdding(false);
        });

    const removeZone = (id: number) => {
        withLoading(BackendClient.deleteEquipmentZone(id)).then(() => {
            refreshZones();
            setAdding(false);
            onChanged();
        });
    };

    const selectTab = (idx: number) => {
        setTab(idx);
        setAdding(false);
    };

    const { kind, weight, count } = SECTIONS[tab];
    const items = equipment.filter(
        (item) => item.kind == kind && item.zone == zone?.id,
    );
    const isBallast = kind == EquipmentKind.Ballast;
    const isAdjustable = kind == EquipmentKind.AdjustableDumbbell;
    const named = hasName(kind);

    return (
        <Modal
            size="md"
            onClose={onClose}
            header={<span>{translate("equipment")}</span>}
            body={
                <div className="equipment">
                    <ZoneSelector
                        zones={zones}
                        selected={zone}
                        onSelect={(id) => {
                            setZoneId(id);
                            setAdding(false);
                        }}
                        onSave={saveZone}
                        onDelete={removeZone}
                    />
                    {zonesLoaded && !zone && (
                        <div className="equipment-empty">
                            {translate("zones_empty")}
                        </div>
                    )}
                    {zone && (
                        <>
                            <NavBar
                                leftItems={SECTIONS.map((section, idx) => ({
                                    label: (
                                        <span>{translate(section.title)}</span>
                                    ),
                                    selected: idx == tab,
                                    onSelected: () => selectTab(idx),
                                }))}
                                rightItems={[]}
                            />
                            <div className="equipment-panel">
                                {items.length == 0 && !adding ? (
                                    <div className="equipment-empty">
                                        {translate("equipment_empty")}
                                    </div>
                                ) : (
                                    <table className="equipment-table">
                                        <colgroup>
                                            {named && (
                                                <col
                                                    className={
                                                        isAdjustable
                                                            ? "col-240"
                                                            : undefined
                                                    }
                                                />
                                            )}
                                            <col
                                                className={
                                                    isAdjustable
                                                        ? undefined
                                                        : "col-120"
                                                }
                                            />
                                            <col className="col-100" />
                                            {isBallast && (
                                                <col className="col-100" />
                                            )}
                                            <col className="col-100" />
                                        </colgroup>
                                        <thead>
                                            <tr>
                                                {named && (
                                                    <th>{translate("name")}</th>
                                                )}
                                                <th>
                                                    {`${translate(weight)} (${getWeightUnit()})`}
                                                </th>
                                                <th>{translate(count)}</th>
                                                {isBallast && (
                                                    <th>{`${translate("equipment_total")} (${getWeightUnit()})`}</th>
                                                )}
                                                <th></th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {items.map((item) => (
                                                <EquipmentRow
                                                    // Remounted with what was saved
                                                    key={JSON.stringify(item)}
                                                    zone={zone.id}
                                                    kind={kind}
                                                    item={item}
                                                    onSave={save}
                                                    onDelete={remove}
                                                />
                                            ))}
                                            {adding && (
                                                <EquipmentRow
                                                    zone={zone.id}
                                                    kind={kind}
                                                    onSave={add}
                                                    onCancel={() =>
                                                        setAdding(false)
                                                    }
                                                />
                                            )}
                                        </tbody>
                                    </table>
                                )}
                                {!adding && (
                                    <div className="equipment-actions">
                                        <Button
                                            startIcon={<AddIcon />}
                                            onClick={() => setAdding(true)}
                                        >
                                            {translate("add")}
                                        </Button>
                                    </div>
                                )}
                            </div>
                        </>
                    )}
                </div>
            }
        />
    );
}
