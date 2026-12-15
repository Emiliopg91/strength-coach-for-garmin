import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useBackendList } from "@/hooks/useBackendList";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { EquipmentKind, EquipmentUpdate } from "@/utils/backend/models";
import { Fragment, useContext } from "react";
import { EquipmentRow, hasName } from "./rows/EquipmentRow";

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

/** Catalog of the gym equipment, by kind, each with a row to add more. */
export function Equipment({ onClose }: Props) {
    const { translate, getWeightUnit } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [equipment, , refresh] = useBackendList(
        BackendClient.getEquipment,
        [],
    );

    const save = (update: EquipmentUpdate) =>
        withLoading(BackendClient.saveEquipment(update)).then(refresh);

    const remove = (id: number) => {
        withLoading(BackendClient.deleteEquipment(id)).then(refresh);
    };

    return (
        <Modal
            onClose={onClose}
            header={<span>{translate("equipment")}</span>}
            body={
                <>
                    {SECTIONS.map(({ kind, title, weight, count }, idx) => (
                        <Fragment key={kind}>
                            {idx > 0 && <br />}
                            <fieldset>
                                <legend>{translate(title)}</legend>
                                <table>
                                    <colgroup>
                                        {hasName(kind) && (
                                            <col className="col-250" />
                                        )}
                                        <col className="col-120" />
                                        <col className="col-120" />
                                        {kind == EquipmentKind.Ballast && (
                                            <col className="col-120" />
                                        )}
                                        <col className="col-100" />
                                    </colgroup>
                                    <thead>
                                        <tr>
                                            {hasName(kind) && (
                                                <th>{translate("name")}</th>
                                            )}
                                            <th>
                                                {`${translate(weight)} (${getWeightUnit()})`}
                                            </th>
                                            <th>{translate(count)}</th>
                                            {kind == EquipmentKind.Ballast && (
                                                <th>{`${translate("equipment_total")} (${getWeightUnit()})`}</th>
                                            )}
                                            <th></th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {equipment
                                            .filter((item) => item.kind == kind)
                                            .map((item) => (
                                                <EquipmentRow
                                                    // Remounted with what was saved
                                                    key={JSON.stringify(item)}
                                                    kind={kind}
                                                    item={item}
                                                    onSave={save}
                                                    onDelete={remove}
                                                />
                                            ))}
                                        <EquipmentRow
                                            kind={kind}
                                            onSave={save}
                                        />
                                    </tbody>
                                </table>
                            </fieldset>
                        </Fragment>
                    ))}
                </>
            }
        />
    );
}
