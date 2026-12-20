import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { IconButton, Tooltip } from "@mui/material";
import { useContext } from "react";
import ArrowUpwardIcon from "@mui/icons-material/ArrowUpward";
import ArrowDownwardIcon from "@mui/icons-material/ArrowDownward";
import ClearIcon from "@mui/icons-material/Clear";

type Props = {
    index: number;
    sameLevel: number;
    onMove: (to: number) => void;
    onDelete: () => void;
};

/** Move up, move down and delete buttons of a step. */
export function StepActions({ index, sameLevel, onMove, onDelete }: Props) {
    const { translate } = useContext(I18nSettingsContext);

    return (
        <div className="step-actions">
            <Tooltip title={translate("move_up")}>
                <span>
                    <IconButton
                        size="small"
                        color="inherit"
                        disabled={index == 0}
                        onClick={() => onMove(index - 1)}
                    >
                        <ArrowUpwardIcon fontSize="small" />
                    </IconButton>
                </span>
            </Tooltip>
            <Tooltip title={translate("move_down")}>
                <span>
                    <IconButton
                        size="small"
                        color="inherit"
                        disabled={index == sameLevel - 1}
                        onClick={() => onMove(index + 1)}
                    >
                        <ArrowDownwardIcon fontSize="small" />
                    </IconButton>
                </span>
            </Tooltip>
            <Tooltip title={translate("delete")}>
                <span>
                    <IconButton
                        size="small"
                        color="error"
                        disabled={sameLevel <= 1}
                        onClick={onDelete}
                    >
                        <ClearIcon fontSize="small" />
                    </IconButton>
                </span>
            </Tooltip>
        </div>
    );
}
