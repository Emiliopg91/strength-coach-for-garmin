import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { useContext, useState } from "react";
import {
    IconButton,
    ListItemText,
    Menu,
    MenuItem,
    MenuList,
    Paper,
    Popper,
    Tooltip,
} from "@mui/material";
import MenuIcon from "@mui/icons-material/Menu";
import MoreHorizIcon from "@mui/icons-material/MoreHoriz";
import ChevronRightIcon from "@mui/icons-material/ChevronRight";
import { DeviceContext } from "@/context/DeviceContext";
import { AssistantContext } from "@/context/AssistantContext";
import "@/styles/Workouts/WorkoutLists.css";

type Props = {
    workoutId: number;
    /** Shown to the user when the assistant is asked about it. */
    workoutName: string;
    dense?: boolean;
    /** Shows a "…" instead of the menu icon. */
    more?: boolean;
    send: boolean;
    onOpenEdit: () => void;
    onOpenDuplicate?: () => void;
    onDelete?: () => void;
    /** Called once the notes of the steps have been recalculated. */
    onNotesRecalculated?: () => void;
    /** Offers to ask the assistant about it; off where the screen has its own button for it. */
    ask?: boolean;
};

export function WorkoutActionsMenu({
    workoutId,
    workoutName,
    send,
    onOpenEdit,
    onOpenDuplicate = undefined,
    onDelete = undefined,
    onNotesRecalculated = undefined,
    ask = true,
    dense = false,
    more = false,
}: Props) {
    const withLoading = useLoadingTask();
    const { translate } = useContext(I18nSettingsContext);
    const { devices } = useContext(DeviceContext);
    const assistant = useContext(AssistantContext);
    const [menuAnchor, setMenuAnchor] = useState<HTMLElement | null>(null);
    const [sendMenuAnchor, setSendMenuAnchor] = useState<HTMLElement | null>(
        null,
    );

    const closeMenus = () => {
        setSendMenuAnchor(null);
        setMenuAnchor(null);
    };

    const sendToDevice = (serial: string) => {
        withLoading(BackendClient.sendToDevice(workoutId, serial));
    };

    const sendToConnect = (serial: string) => {
        withLoading(BackendClient.sendToConnect(workoutId, serial));
    };

    const recalculateNotes = () => {
        withLoading(BackendClient.recalculateWorkoutNotes(workoutId)).then(() =>
            onNotesRecalculated?.(),
        );
    };

    const saveAsPdf = () => {
        withLoading(BackendClient.loadWorkoutPage(workoutId));
    };

    const exportAsFit = () => {
        withLoading(BackendClient.exportWorkout(workoutId));
    };

    const workoutDevices = devices
        .filter((d) => {
            return d.strength;
        })
        .toSorted((a, b) => a.name.localeCompare(b.name));

    return (
        <>
            <Tooltip title={translate("actions")}>
                <IconButton
                    size={dense ? "small" : "medium"}
                    className={dense ? "no-padding" : undefined}
                    onClick={(e) => setMenuAnchor(e.currentTarget)}
                >
                    {more ? (
                        <MoreHorizIcon fontSize={dense ? "small" : "medium"} />
                    ) : (
                        <MenuIcon fontSize={dense ? "small" : "medium"} />
                    )}
                </IconButton>
            </Tooltip>
            <Menu
                anchorEl={menuAnchor}
                open={Boolean(menuAnchor)}
                onClose={closeMenus}
                anchorOrigin={{ vertical: "bottom", horizontal: "right" }}
                transformOrigin={{ vertical: "top", horizontal: "right" }}
            >
                <MenuItem
                    onClick={() => {
                        closeMenus();
                        onOpenEdit();
                    }}
                >
                    <ListItemText>{translate("edit_workout")}</ListItemText>
                </MenuItem>
                <MenuItem
                    onClick={() => {
                        closeMenus();
                        recalculateNotes();
                    }}
                >
                    <ListItemText>
                        {translate("recalculate_notes")}
                    </ListItemText>
                </MenuItem>
                <MenuItem
                    onClick={(e) => setSendMenuAnchor(e.currentTarget)}
                    onMouseEnter={(e) => setSendMenuAnchor(e.currentTarget)}
                    // The Popper is a React child, so hovering it doesn't count as leaving
                    onMouseLeave={() => setSendMenuAnchor(null)}
                    selected={Boolean(sendMenuAnchor)}
                    disabled={workoutDevices.length == 0 || !send}
                >
                    <ListItemText>{translate("send_to")}</ListItemText>
                    <ChevronRightIcon fontSize="small" />
                    <Popper
                        anchorEl={sendMenuAnchor}
                        open={Boolean(sendMenuAnchor)}
                        placement="left-start"
                        className="workout-send-popper"
                    >
                        <Paper elevation={8}>
                            <MenuList>
                                {workoutDevices.map((device, idx) => {
                                    // Plugged in USB first, then Connect; otherwise send_to_device leaves it pending for the next plug
                                    const viaConnect =
                                        !device.usb && device.connect;
                                    return (
                                        <MenuItem
                                            key={"dev-" + idx}
                                            onClick={(e) => {
                                                e.stopPropagation();
                                                closeMenus();
                                                if (viaConnect) {
                                                    sendToConnect(
                                                        device.serialNumber,
                                                    );
                                                } else {
                                                    sendToDevice(
                                                        device.serialNumber,
                                                    );
                                                }
                                            }}
                                        >
                                            {device.name +
                                                (viaConnect
                                                    ? " (Connect)"
                                                    : "")}
                                        </MenuItem>
                                    );
                                })}
                            </MenuList>
                        </Paper>
                    </Popper>
                </MenuItem>
                <MenuItem
                    onClick={() => {
                        closeMenus();
                        saveAsPdf();
                    }}
                >
                    <ListItemText>{translate("save_as_pdf")}</ListItemText>
                </MenuItem>
                <MenuItem
                    onClick={() => {
                        closeMenus();
                        exportAsFit();
                    }}
                >
                    <ListItemText>{translate("export_as_fit")}</ListItemText>
                </MenuItem>
                {ask && assistant.available && (
                    <MenuItem
                        onClick={() => {
                            closeMenus();
                            assistant.askAbout({
                                kind: "workout",
                                id: String(workoutId),
                                label: workoutName,
                            });
                        }}
                    >
                        <ListItemText>
                            {translate("assistant_ask_about")}
                        </ListItemText>
                    </MenuItem>
                )}
                {onOpenDuplicate && (
                    <MenuItem
                        onClick={() => {
                            closeMenus();
                            onOpenDuplicate();
                        }}
                    >
                        <ListItemText>{translate("duplicate")}</ListItemText>
                    </MenuItem>
                )}
                {onDelete && (
                    <MenuItem
                        onClick={() => {
                            closeMenus();
                            onDelete();
                        }}
                    >
                        <ListItemText>
                            {translate("delete_workout")}
                        </ListItemText>
                    </MenuItem>
                )}
            </Menu>
        </>
    );
}
