import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import {
    Button,
    Dialog,
    DialogActions,
    DialogContent,
    DialogContentText,
    DialogTitle,
} from "@mui/material";
import { useContext } from "react";
import { closeUnlessBackdrop } from "@/utils/DialogUtils";

type Props = {
    /** Translation key of the title. */
    title: string;
    /** Translation key of the message. */
    message: string;
    /** Values for the placeholders of the message. */
    messageValues?: string[];
    /** Translation key of the confirm button. */
    confirmLabel: string;
    onConfirm: () => void;
    onCancel: () => void;
};

/** Asks to confirm a destructive action, with the confirm button in the error color. */
export function ConfirmDialog({
    title,
    message,
    messageValues,
    confirmLabel,
    onConfirm,
    onCancel,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);

    return (
        <Dialog open={true} onClose={closeUnlessBackdrop(onCancel)}>
            <DialogTitle>{translate(title)}</DialogTitle>
            <DialogContent>
                <DialogContentText>
                    {translate(message, messageValues)}
                </DialogContentText>
            </DialogContent>
            <DialogActions>
                <Button onClick={onCancel}>{translate("cancel")}</Button>
                <Button variant="contained" color="error" onClick={onConfirm}>
                    {translate(confirmLabel)}
                </Button>
            </DialogActions>
        </Dialog>
    );
}
