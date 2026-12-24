import { ConfirmDialog } from "@/components/Dialogs/ConfirmDialog";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { EquipmentZoneItem } from "@/utils/backend/models";
import AddIcon from "@mui/icons-material/Add";
import CloseIcon from "@mui/icons-material/Close";
import DeleteIcon from "@mui/icons-material/Delete";
import EditIcon from "@mui/icons-material/Edit";
import SaveIcon from "@mui/icons-material/Save";
import { IconButton, MenuItem, TextField, Tooltip } from "@mui/material";
import { KeyboardEvent, useContext, useState } from "react";

type Props = {
    zones: EquipmentZoneItem[];
    /** Undefined without zones. */
    selected: EquipmentZoneItem | undefined;
    onSelect: (id: number) => void;
    /** Renames the zone, or adds one with a null id. */
    onSave: (id: number | null, name: string) => Promise<void>;
    onDelete: (id: number) => void;
};

/** Chooses the training zone whose equipment is shown, and adds, renames and deletes them. */
export function ZoneSelector({
    zones,
    selected,
    onSelect,
    onSave,
    onDelete,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);
    // The zone being named, with a null id for a new one
    const [editing, setEditing] = useState<{
        id: number | null;
        name: string;
    } | null>(null);
    const [confirmingDelete, setConfirmingDelete] = useState(false);

    const name = editing?.name.trim() ?? "";
    const valid =
        name != "" &&
        !zones.some(
            (zone) =>
                zone.id != editing?.id &&
                zone.name.toLowerCase() == name.toLowerCase(),
        );

    const save = () => {
        if (editing && valid) {
            onSave(editing.id, name).then(() => setEditing(null));
        }
    };

    const onKeyDown = (e: KeyboardEvent) => {
        if (e.key == "Enter") {
            save();
        } else if (e.key == "Escape") {
            // Only the name, not the whole dialog
            e.stopPropagation();
            setEditing(null);
        }
    };

    const button = (
        label: string,
        icon: React.ReactNode,
        action: () => void,
    ) => (
        <Tooltip title={translate(label)}>
            <IconButton onClick={action} aria-label={translate(label)}>
                {icon}
            </IconButton>
        </Tooltip>
    );

    if (editing) {
        return (
            <div className="equipment-zone">
                <TextField
                    size="small"
                    autoFocus
                    label={translate("zone")}
                    value={editing.name}
                    error={editing.name != "" && !valid}
                    onChange={(e) =>
                        setEditing({ ...editing, name: e.target.value })
                    }
                    onKeyDown={onKeyDown}
                    slotProps={{ htmlInput: { maxLength: 30 } }}
                />
                <IconButton
                    onClick={save}
                    disabled={!valid}
                    aria-label={translate("save")}
                >
                    <SaveIcon />
                </IconButton>
                {button("cancel", <CloseIcon />, () => setEditing(null))}
            </div>
        );
    }

    return (
        <div className="equipment-zone">
            {selected && (
                <>
                    <TextField
                        select
                        size="small"
                        label={translate("zone")}
                        value={selected.id}
                        onChange={(e) => onSelect(Number(e.target.value))}
                    >
                        {zones.map(({ id, name }) => (
                            <MenuItem key={id} value={id}>
                                {name}
                            </MenuItem>
                        ))}
                    </TextField>
                    {button("rename_zone", <EditIcon />, () =>
                        setEditing({ ...selected }),
                    )}
                    {button("delete_zone", <DeleteIcon />, () =>
                        setConfirmingDelete(true),
                    )}
                </>
            )}
            {button("add_zone", <AddIcon />, () =>
                setEditing({ id: null, name: "" }),
            )}
            {selected && confirmingDelete && (
                <ConfirmDialog
                    title="delete_zone"
                    message="confirm_delete_zone"
                    messageValues={[selected.name]}
                    confirmLabel="delete"
                    onConfirm={() => {
                        setConfirmingDelete(false);
                        onDelete(selected.id);
                    }}
                    onCancel={() => setConfirmingDelete(false)}
                />
            )}
        </div>
    );
}
