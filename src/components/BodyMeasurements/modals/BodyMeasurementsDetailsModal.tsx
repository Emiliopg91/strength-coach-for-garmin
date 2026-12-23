import { ConfirmDialog } from "@/components/Dialogs/ConfirmDialog";
import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { BodyMeasurementsItem } from "@/utils/backend/models";
import { MEASUREMENTS } from "@/utils/BodyMeasurementsUtils";
import { Button } from "@mui/material";
import { useContext, useState } from "react";

type Props = {
    entry: BodyMeasurementsItem;
    onClose: () => void;
    onEdit: () => void;
    onDeleted: () => void;
};

export function BodyMeasurementsDetailsModal({
    entry,
    onClose,
    onEdit,
    onDeleted,
}: Props) {
    const { translate, formatDate, formatNumber } =
        useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [confirmDelete, setConfirmDelete] = useState(false);

    const deleteEntry = () => {
        setConfirmDelete(false);
        withLoading(BackendClient.deleteBodyMeasurements(entry.date)).then(
            () => {
                onDeleted();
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
                            {MEASUREMENTS.map(({ key, label }) => (
                                <tr key={key}>
                                    <td>{translate(label)}:</td>
                                    <td>
                                        {entry[key] == null
                                            ? "-"
                                            : `${formatNumber(entry[key], 1)} cm`}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                    <hr />
                    <div className="list-action-bar-row">
                        <Button
                            className="full-width-button mr-5"
                            variant="contained"
                            onClick={onEdit}
                        >
                            {translate("edit_entry")}
                        </Button>
                        <Button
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
