import { AppContext } from "@/context/AppContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BackendClient } from "@/utils/backend/client";
import { BodyMetricListItem } from "@/utils/backend/models";
import { BodyMetricsUtils } from "@/utils/BodyMetricsUtils";
import { useContext, useState } from "react";
import { Button } from "@mui/material";
import { Modal } from "@/components/Dialogs/Modal";
import { ConfirmDialog } from "../../Dialogs/ConfirmDialog";

type Props = {
    measures: BodyMetricListItem;
    onClose: () => void;
    onDelete: () => void;
};

export function BodyMetricsDetailsModal({
    measures,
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
    const ffmi = BodyMetricsUtils.ffmi(
        measures.weight,
        measures.fatRatio,
        user.height,
    );

    const deleteEntry = () => {
        setConfirmDelete(false);
        withLoading(BackendClient.deleteBodyMetric(measures.date)).then(() => {
            onDelete();
            onClose();
        });
    };

    return (
        <Modal
            onClose={onClose}
            header={<span>{formatDate(measures.date)}</span>}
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
                                    {formatNumber(fromKg(measures.weight), 1)}{" "}
                                    {getWeightUnit()}
                                </td>
                            </tr>
                            <tr>
                                <td>{translate("fat_ratio")}:</td>
                                <td>
                                    {formatPercent(measures.fatRatio / 100, 1)}
                                </td>
                            </tr>
                            <tr>
                                <td>{translate("fat_mass")}:</td>
                                <td>
                                    {formatNumber(
                                        fromKg(
                                            measures.weight *
                                                (measures.fatRatio / 100),
                                        ),
                                        1,
                                    )}{" "}
                                    {getWeightUnit()}
                                </td>
                            </tr>
                            <tr>
                                <td>{translate("muscle_mass")}:</td>
                                <td>
                                    {formatNumber(
                                        fromKg(measures.muscleMass),
                                        1,
                                    )}{" "}
                                    {getWeightUnit()}
                                </td>
                            </tr>
                            <tr>
                                <td>{translate("water_ratio")}:</td>
                                <td>
                                    {formatPercent(
                                        measures.waterRatio / 100,
                                        1,
                                    )}
                                </td>
                            </tr>
                            <tr>
                                <td>{translate("water_mass")}:</td>
                                <td>
                                    {formatNumber(
                                        fromKg(
                                            measures.weight *
                                                (measures.waterRatio / 100),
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
