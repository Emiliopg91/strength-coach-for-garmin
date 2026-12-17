import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { useContext, useState } from "react";
import { Button, Menu, MenuItem } from "@mui/material";
import InputIcon from "@mui/icons-material/Input";
import { DeviceContext } from "@/context/DeviceContext";
import { AppContext } from "@/context/AppContext";

type Props = {
    onImported: () => void;
    /** Button with an icon and its own width, instead of one that fills its place. */
    inline?: boolean;
    size?: "small" | "medium";
};

export function ImportActivitiesMenu({
    onImported,
    inline = false,
    size = "medium",
}: Props) {
    const { devices } = useContext(DeviceContext);
    const { connectUser } = useContext(AppContext);
    const withLoading = useLoadingTask();
    const { translate } = useContext(I18nSettingsContext);
    const [importMenuAnchor, setImportMenuAnchor] = useState<{
        top: number;
        left: number;
    } | null>(null);

    const usbDevices = devices.filter((ad) => ad.usb);

    const buttonProps = inline
        ? { variant: "contained" as const, startIcon: <InputIcon />, size }
        : {
              variant: "contained" as const,
              className: "full-width-button",
              size,
          };

    const importFromDisk = () => {
        withLoading(BackendClient.importFromFiles()).then((count) => {
            if (count > 0) {
                onImported();
            }
        });
    };

    const importDevice = (serial: string) => {
        withLoading(BackendClient.importFromDevice(serial)).then((count) => {
            if (count > 0) {
                onImported();
            }
        });
    };

    const importFromGarminConnect = () => {
        withLoading(BackendClient.importFromConnect()).then((count) => {
            if (count > 0) {
                onImported();
            }
        });
    };

    return (
        <>
            {usbDevices.length == 0 && !connectUser && (
                <Button
                    id="import-file-toggle"
                    {...buttonProps}
                    onClick={importFromDisk}
                >
                    {translate("import_from_disk")}
                </Button>
            )}
            {(usbDevices.length > 0 || connectUser) && (
                <>
                    <Button
                        id="import-file-toggle"
                        {...buttonProps}
                        onClick={(e) =>
                            setImportMenuAnchor({
                                top: e.clientY,
                                left: e.clientX,
                            })
                        }
                    >
                        {translate("import_activities")}
                    </Button>
                    <Menu
                        id="import-file-menu"
                        anchorReference="anchorPosition"
                        anchorPosition={importMenuAnchor ?? undefined}
                        open={Boolean(importMenuAnchor)}
                        onClose={() => setImportMenuAnchor(null)}
                        anchorOrigin={{ vertical: "top", horizontal: "left" }}
                        transformOrigin={{
                            vertical: "bottom",
                            horizontal: "left",
                        }}
                    >
                        <MenuItem
                            onClick={() => {
                                setImportMenuAnchor(null);
                                importFromDisk();
                            }}
                        >
                            {translate("import_from_disk")}
                        </MenuItem>
                        {connectUser && (
                            <MenuItem
                                onClick={() => {
                                    setImportMenuAnchor(null);
                                    importFromGarminConnect();
                                }}
                            >
                                {translate("import_garmin_connect")}
                            </MenuItem>
                        )}
                        {usbDevices.map((device, idx) => (
                            <MenuItem
                                key={"dev-" + idx}
                                onClick={() => {
                                    setImportMenuAnchor(null);
                                    importDevice(device.serialNumber);
                                }}
                            >
                                {translate("import_from_device", [device.name])}
                            </MenuItem>
                        ))}
                    </Menu>
                </>
            )}
        </>
    );
}
