import { ConfirmDialog } from "@/components/Dialogs/ConfirmDialog";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { EquipmentUtils } from "@/utils/EquipmentUtils";
import {
    EquipmentItem,
    EquipmentKind,
    EquipmentUpdate,
} from "@/utils/backend/models";
import AddIcon from "@mui/icons-material/Add";
import CloseIcon from "@mui/icons-material/Close";
import DeleteIcon from "@mui/icons-material/Delete";
import SaveIcon from "@mui/icons-material/Save";
import { IconButton, TextField } from "@mui/material";
import { KeyboardEvent, useContext, useState } from "react";

type Props = {
    /** Zone it is at, or added to. */
    zone: number;
    kind: EquipmentKind;
    /** Equipment to edit; without it the row adds a new one. */
    item?: EquipmentItem;
    onSave: (update: EquipmentUpdate) => Promise<void>;
    onDelete?: (id: number) => void;
    /** Gives up adding a new one. */
    onCancel?: () => void;
};

/** Whether the kind has a name: plates and bands are told apart by their weight. */
export const hasName = (kind: EquipmentKind) =>
    kind != EquipmentKind.Plate && kind != EquipmentKind.Band;

/**
 * Editable piece of equipment. Plates and bands have no name, as their weight tells them apart, and
 * ballast is given by its ingots, along with what they add up to. Adjustable dumbbells have the list
 * of weights that can be selected on them.
 */
export function EquipmentRow({
    zone,
    kind,
    item,
    onSave,
    onDelete,
    onCancel,
}: Props) {
    const { translate, fromKg, toKg, formatNumber } =
        useContext(I18nSettingsContext);

    const isBallast = kind == EquipmentKind.Ballast;
    const isAdjustable = kind == EquipmentKind.AdjustableDumbbell;
    const displayed = (kg: number) => EquipmentUtils.displayWeight(fromKg(kg));
    // The list of them for adjustable dumbbells
    const initialWeight = !item
        ? ""
        : isAdjustable
          ? EquipmentUtils.displayWeights(item.weights.map(fromKg))
          : String(displayed(item.weight));
    const initialCount = item ? String(item.count) : "";
    const [name, setName] = useState(item?.name ?? "");
    const [weight, setWeight] = useState(initialWeight);
    const [count, setCount] = useState(initialCount);
    const [confirmingDelete, setConfirmingDelete] = useState(false);

    const named = hasName(kind);
    const parsedWeights = isAdjustable
        ? EquipmentUtils.parseWeights(weight)
        : null;
    // The heaviest one for adjustable dumbbells
    const parsedWeight = isAdjustable
        ? (parsedWeights?.at(-1) ?? null)
        : EquipmentUtils.parseWeight(weight);
    const parsedCount = EquipmentUtils.parseCount(count);
    const changed =
        name != (item?.name ?? "") ||
        weight != initialWeight ||
        count != initialCount;
    const nameMissing = named && name.trim() == "";
    // A new row isn't wrong until something is typed in it
    const showErrors = item != null || changed;

    const save = () => {
        if (!changed || nameMissing || !parsedWeight || !parsedCount) {
            return;
        }
        onSave({
            id: item?.id ?? null,
            zone,
            kind,
            name,
            // Untouched, it goes back as it was instead of rounded in the display unit
            weight:
                item && weight == initialWeight
                    ? item.weight
                    : toKg(parsedWeight),
            weights: (parsedWeights ?? []).map(
                (selectable) =>
                    item?.weights.find((kg) => displayed(kg) == selectable) ??
                    toKg(selectable),
            ),
            count: parsedCount,
        }).then(() => {
            if (!item) {
                setName("");
                setWeight("");
                setCount("");
            }
        });
    };

    const onKeyDown = (e: KeyboardEvent) => {
        if (e.key == "Enter") {
            save();
        } else if (e.key == "Escape" && onCancel) {
            // Only the new row, not the whole dialog
            e.stopPropagation();
            onCancel();
        }
    };

    const remove = () => {
        if (!item || !onDelete) {
            return;
        }
        if (item.exercises > 0 && !confirmingDelete) {
            setConfirmingDelete(true);
            return;
        }
        setConfirmingDelete(false);
        onDelete(item.id);
    };

    const numberField = (
        label: string,
        value: string,
        setValue: (value: string) => void,
        valid: boolean,
        step: number,
        autoFocus = false,
    ) => (
        <TextField
            type="number"
            autoFocus={autoFocus}
            size="small"
            fullWidth
            value={value}
            error={showErrors && !valid}
            onChange={(e) => setValue(e.target.value)}
            onKeyDown={onKeyDown}
            slotProps={{
                htmlInput: {
                    className: "no-spinner text-center",
                    min: 0,
                    step,
                    "aria-label": translate(label),
                },
            }}
        />
    );

    return (
        <tr>
            {named && (
                <td>
                    <TextField
                        size="small"
                        fullWidth
                        autoFocus={!item}
                        value={name}
                        error={showErrors && nameMissing}
                        onChange={(e) => setName(e.target.value)}
                        onKeyDown={onKeyDown}
                        slotProps={{
                            htmlInput: {
                                maxLength: 30,
                                "aria-label": translate("name"),
                            },
                        }}
                    />
                </td>
            )}
            <td>
                {isAdjustable ? (
                    <TextField
                        size="small"
                        fullWidth
                        value={weight}
                        placeholder="2.5; 5; 7.5; 10"
                        error={showErrors && parsedWeights == null}
                        onChange={(e) => setWeight(e.target.value)}
                        onKeyDown={onKeyDown}
                        slotProps={{
                            htmlInput: {
                                "aria-label": translate(
                                    "equipment_selectable_weights",
                                ),
                            },
                        }}
                    />
                ) : (
                    numberField(
                        isBallast ? "equipment_ingot_weight" : "weight",
                        weight,
                        setWeight,
                        parsedWeight != null,
                        0.01,
                        !item && !named,
                    )
                )}
            </td>
            <td>
                {numberField(
                    isBallast ? "equipment_ingots" : "equipment_units",
                    count,
                    setCount,
                    parsedCount != null,
                    1,
                )}
            </td>
            {isBallast && (
                <td className="text-center">
                    {parsedWeight && parsedCount
                        ? formatNumber(parsedWeight * parsedCount, 2)
                        : "-"}
                </td>
            )}
            <td>
                <IconButton
                    onClick={save}
                    disabled={
                        !changed || nameMissing || !parsedWeight || !parsedCount
                    }
                    aria-label={translate(item ? "save" : "add")}
                >
                    {item ? <SaveIcon /> : <AddIcon />}
                </IconButton>
                {item && (
                    <IconButton
                        onClick={remove}
                        aria-label={translate("delete")}
                    >
                        <DeleteIcon />
                    </IconButton>
                )}
                {!item && onCancel && (
                    <IconButton
                        onClick={onCancel}
                        aria-label={translate("cancel")}
                    >
                        <CloseIcon />
                    </IconButton>
                )}
                {item && confirmingDelete && (
                    <ConfirmDialog
                        title="delete_equipment"
                        message="confirm_delete_equipment"
                        messageValues={[String(item.exercises)]}
                        confirmLabel="delete"
                        onConfirm={remove}
                        onCancel={() => setConfirmingDelete(false)}
                    />
                )}
            </td>
        </tr>
    );
}
