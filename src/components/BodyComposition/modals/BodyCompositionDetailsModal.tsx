import { AppContext } from "@/context/AppContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BackendClient } from "@/utils/backend/client";
import { BodyCompositionItem } from "@/utils/backend/models";
import { BodyCompositionUtils } from "@/utils/BodyCompositionUtils";
import { useContext, useState } from "react";
import { Button } from "@mui/material";
import { Modal } from "@/components/Dialogs/Modal";
import { ConfirmDialog } from "../../Dialogs/ConfirmDialog";

type Props = {
    entry: BodyCompositionItem;
    onClose: () => void;
    onDelete: () => void;
};

export function BodyCompositionDetailsModal({
    entry,
    onClose,
    onDelete,
}: Props) {
    const withLoading = useLoadingTask();
    const {
        translate,
        fromKg,
        getWeightUnit,
        formatDate,
        formatNumber,
        formatPercent,
    } = useContext(I18nSettingsContext);
    const { user } = useContext(AppContext);

    const [confirmDelete, setConfirmDelete] = useState(false);
    const ffmi = BodyCompositionUtils.ffmi(
        entry.weight,
        entry.fatRatio,
        user.height,
    );

    const deleteEntry = () => {
        setConfirmDelete(false);
        withLoading(BackendClient.deleteBodyComposition(entry.date)).then(
            () => {
                onDelete();
                onClose();
            },
        );
    };

    return (
        <Modal
            onClose={onClose}
            header={<span>{formatDate(entry.date)}</span>}
            body={
                <>
                    <table id="workout-details-table">
                        <colgroup>
                            <col className="col-200" />
                            <col className="col-150" />
                            <col />
                        </colgroup>
                        <tbody>
                            <tr>
                                <td>{translate("weight")}:</td>
                                <td>
                                    {formatNumber(fromKg(entry.weight), 1)}{" "}
                                    {getWeightUnit()}
                                </td>
                            </tr>
                            <tr>
                                <td>{translate("fat_ratio")}:</td>
                                <td>
                                    {formatPercent(entry.fatRatio / 100, 1)}
                                </td>
                            </tr>
                            <tr>
                                <td>{translate("fat_mass")}:</td>
                                <td>
                                    {formatNumber(
                                        fromKg(
                                            entry.weight *
                                                (entry.fatRatio / 100),
                                        ),
                                        1,
                                    )}{" "}
                                    {getWeightUnit()}
                                </td>
                            </tr>
                            <tr>
                                <td>{translate("muscle_mass")}:</td>
                                <td>
                                    {formatNumber(fromKg(entry.muscleMass), 1)}{" "}
                                    {getWeightUnit()}
                                </td>
                            </tr>
                            <tr>
                                <td>{translate("water_ratio")}:</td>
                                <td>
                                    {formatPercent(entry.waterRatio / 100, 1)}
                                </td>
                            </tr>
                            <tr>
                                <td>{translate("water_mass")}:</td>
                                <td>
                                    {formatNumber(
                                        fromKg(
                                            entry.weight *
                                                (entry.waterRatio / 100),
                                        ),
                                        1,
                                    )}{" "}
                                    {getWeightUnit()}
                                </td>
                            </tr>
                            <tr>
                                <td>{translate("ffmi")}:</td>
                                <td>
                                    {ffmi == undefined
                                        ? "-"
                                        : formatNumber(ffmi, 1)}
                                </td>
                            </tr>
                        </tbody>
                    </table>
                    <div>
                        <hr />
                        <Button
                            id="import-button"
                            className="full-width-button"
                            variant="contained"
                            color="error"
                            onClick={() => setConfirmDelete(true)}
                        >
                            {translate("delete_entry")}
                        </Button>
                    </div>
                    {confirmDelete && (
                        <ConfirmDialog
                            title="delete_entry"
                            message="confirm_delete_body_entry"
                            confirmLabel="delete"
                            onConfirm={deleteEntry}
                            onCancel={() => setConfirmDelete(false)}
                        />
                    )}
                </>
            }
        />
    );
}
