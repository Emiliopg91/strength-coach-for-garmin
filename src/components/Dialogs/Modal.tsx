import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import {
    Box,
    Dialog,
    DialogContent,
    DialogTitle,
    IconButton,
} from "@mui/material";
import CloseIcon from "@mui/icons-material/Close";
import { JSX, useContext } from "react";
import { closeUnlessBackdrop } from "@/utils/DialogUtils";

type Props = {
    /** Left part of the title bar: a title or a field, cut with an ellipsis when too long. */
    header: JSX.Element;
    /** Content, below a divider. */
    body: JSX.Element;
    onClose: () => void;
    /** Buttons of the title bar, left of the close button. */
    actions?: JSX.Element;
    /** Takes the whole width up to this breakpoint; without it the dialog fits its content. */
    size?: "xs" | "sm" | "md";
};

/**
 * Dialog of a modal: title bar with its actions and a close button, and the content. A click outside
 * doesn't close it, so a stray click doesn't throw away what it shows; Escape does.
 */
export function Modal({ header, body, onClose, actions, size }: Props) {
    const { translate } = useContext(I18nSettingsContext);

    return (
        <Dialog
            open={true}
            onClose={closeUnlessBackdrop(onClose)}
            fullWidth={size !== undefined}
            maxWidth={size}
        >
            <DialogTitle
                sx={{ display: "flex", alignItems: "center", gap: 1, pr: 1 }}
            >
                <Box
                    sx={{
                        flex: 1,
                        minWidth: 0,
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                        whiteSpace: "nowrap",
                    }}
                >
                    {header}
                </Box>
                {actions}
                <IconButton onClick={onClose} aria-label={translate("close")}>
                    <CloseIcon />
                </IconButton>
            </DialogTitle>
            <DialogContent dividers>{body}</DialogContent>
        </Dialog>
    );
}
