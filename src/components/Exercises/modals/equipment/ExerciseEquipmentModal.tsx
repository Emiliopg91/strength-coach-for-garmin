import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import {
    EquipmentItem,
    EquipmentKind,
    EquipmentZoneItem,
    ExerciseLoading,
} from "@/utils/backend/models";
import { MenuItem, Select, Switch } from "@mui/material";
import { useContext } from "react";

type Props = {
    zones: EquipmentZoneItem[];
    zone: number;
    onZoneChange: (zone: number) => void;
    /** That of the zone. */
    equipment: EquipmentItem[];
    loading: ExerciseLoading;
    unilateral: boolean;
    onChange: (loading: ExerciseLoading) => void;
    onClose: () => void;
};

/**
 * Chooses the bar, or plates without one, and the ballast of an exercise, or loads it with bands
 * alone, in a zone. Each selector is only shown if the catalog has something to choose.
 */
export function ExerciseEquipmentModal({
    zones,
    zone,
    onZoneChange,
    equipment,
    loading,
    unilateral,
    onChange,
    onClose,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);

    const dumbbells = equipment.filter(
        (item) =>
            item.kind == EquipmentKind.Dumbbell ||
            item.kind == EquipmentKind.AdjustableDumbbell,
    );
    const bars = equipment.filter(
        (item) =>
            item.kind == EquipmentKind.Barbell || dumbbells.includes(item),
    );
    const ballasts = equipment.filter(
        (item) => item.kind == EquipmentKind.Ballast,
    );

    const hasBands = equipment.some((item) => item.kind == EquipmentKind.Band);
    const hasPlates = equipment.some(
        (item) => item.kind == EquipmentKind.Plate,
    );

    const isDumbbell = (id: number | null) =>
        dumbbells.some((item) => item.id == id);
    const usualDumbbells = unilateral ? 1 : 2;

    const selector = (
        label: string,
        none: string,
        items: EquipmentItem[],
        value: number | null,
        onSelect: (id: number | null) => void,
    ) =>
        items.length > 0 && (
            <tr>
                <td>{translate(label)}:</td>
                <td>
                    <Select
                        size="small"
                        fullWidth
                        // Ids start at 1
                        value={value ?? 0}
                        onChange={(e) => onSelect(e.target.value || null)}
                        inputProps={{ "aria-label": translate(label) }}
                    >
                        <MenuItem value={0}>{translate(none)}</MenuItem>
                        {items.map((item) => (
                            <MenuItem key={item.id} value={item.id}>
                                {item.name}
                            </MenuItem>
                        ))}
                    </Select>
                </td>
            </tr>
        );

    return (
        <Modal
            onClose={onClose}
            header={<span>{translate("equipment")}</span>}
            body={
                <table>
                    <colgroup>
                        <col className="col-180" />
                        <col className="col-250" />
                    </colgroup>
                    <tbody>
                        {zones.length > 1 && (
                            <tr>
                                <td>{translate("zone")}:</td>
                                <td>
                                    <Select
                                        size="small"
                                        fullWidth
                                        value={zone}
                                        onChange={(e) =>
                                            onZoneChange(e.target.value)
                                        }
                                        inputProps={{
                                            "aria-label": translate("zone"),
                                        }}
                                    >
                                        {zones.map(({ id, name }) => (
                                            <MenuItem key={id} value={id}>
                                                {name}
                                            </MenuItem>
                                        ))}
                                    </Select>
                                </td>
                            </tr>
                        )}
                        {(hasBands || loading.bands) && (
                            <tr>
                                <td>{translate("exercise_bands")}:</td>
                                <td>
                                    <Switch
                                        checked={loading.bands}
                                        // They go alone
                                        onChange={(e) =>
                                            onChange({
                                                bar: null,
                                                ballast: null,
                                                dumbbells: null,
                                                bands: e.target.checked,
                                                plates: false,
                                            })
                                        }
                                        slotProps={{
                                            input: {
                                                "aria-label":
                                                    translate("exercise_bands"),
                                            },
                                        }}
                                    />
                                </td>
                            </tr>
                        )}
                        {!loading.bands && (hasPlates || loading.plates) && (
                            <tr>
                                <td>{translate("exercise_plates")}:</td>
                                <td>
                                    <Switch
                                        checked={loading.plates}
                                        // Instead of a bar
                                        onChange={(e) =>
                                            onChange({
                                                ...loading,
                                                bar: null,
                                                dumbbells: null,
                                                plates: e.target.checked,
                                            })
                                        }
                                        slotProps={{
                                            input: {
                                                "aria-label":
                                                    translate(
                                                        "exercise_plates",
                                                    ),
                                            },
                                        }}
                                    />
                                </td>
                            </tr>
                        )}
                        {!loading.bands &&
                            !loading.plates &&
                            selector(
                                "exercise_bar",
                                "exercise_no_bar",
                                bars,
                                loading.bar,
                                (bar) =>
                                    onChange({
                                        ...loading,
                                        bar,
                                        dumbbells: isDumbbell(bar)
                                            ? loading.dumbbells
                                            : null,
                                    }),
                            )}
                        {isDumbbell(loading.bar) && (
                            <tr>
                                <td>{translate("equipment_dumbbells")}:</td>
                                <td>
                                    <Select
                                        size="small"
                                        fullWidth
                                        value={
                                            loading.dumbbells ?? usualDumbbells
                                        }
                                        onChange={(e) =>
                                            onChange({
                                                ...loading,
                                                // The usual ones keep following the unilateral switch
                                                dumbbells:
                                                    e.target.value ==
                                                    usualDumbbells
                                                        ? null
                                                        : e.target.value,
                                            })
                                        }
                                        inputProps={{
                                            "aria-label": translate(
                                                "equipment_dumbbells",
                                            ),
                                        }}
                                    >
                                        <MenuItem value={1}>1</MenuItem>
                                        <MenuItem value={2}>2</MenuItem>
                                    </Select>
                                </td>
                            </tr>
                        )}
                        {!loading.bands &&
                            selector(
                                "exercise_ballast",
                                "exercise_no_ballast",
                                ballasts,
                                loading.ballast,
                                (ballast) => onChange({ ...loading, ballast }),
                            )}
                    </tbody>
                </table>
            }
        />
    );
}
