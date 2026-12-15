import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { KeyboardEvent, useContext, useEffect, useState } from "react";
import {
    Button,
    FormHelperText,
    MenuItem,
    Select,
    TextField,
} from "@mui/material";
import { ConfirmDialog } from "@/components/Dialogs/ConfirmDialog";
import { Modal } from "@/components/Dialogs/Modal";

type Props = {
    onClose: () => void;
};

// Same rule the backend checks: the name is used as a folder and keyring key
const PROFILE_NAME_PATTERN = /^[A-Za-z0-9_-][A-Za-z0-9._-]*$/;

export function Profiles({ onClose }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();

    const [currentName, setCurrentName] = useState("");
    const [name, setName] = useState("");
    const [error, setError] = useState<string | null>(null);
    const [profiles, setProfiles] = useState<string[]>([]);
    const [switchError, setSwitchError] = useState<string | null>(null);
    const [newName, setNewName] = useState("");
    const [createError, setCreateError] = useState<string | null>(null);
    const [backupError, setBackupError] = useState<string | null>(null);
    const [confirmingRestore, setConfirmingRestore] = useState(false);

    useEffect(() => {
        void BackendClient.getProfileName().then((profile) => {
            setCurrentName(profile);
            setName(profile);
        });
        refreshProfiles();
    }, []);

    function refreshProfiles() {
        void BackendClient.getProfiles().then(setProfiles);
    }

    const trimmed = name.trim();
    const valid = PROFILE_NAME_PATTERN.test(trimmed);
    const changed = trimmed != currentName;

    const rename = () => {
        setError(null);
        // On success the app restarts on the renamed profile, so only a failure resolves here
        withLoading(BackendClient.renameProfile(trimmed)).catch((e) =>
            setError(String(e)),
        );
    };

    const switchProfile = (profile: string) => {
        if (profile == currentName) return;
        setSwitchError(null);
        // On success the app restarts on that profile, so only a failure resolves here
        withLoading(BackendClient.switchProfile(profile)).catch((e) =>
            setSwitchError(String(e)),
        );
    };

    const backup = () => {
        setBackupError(null);
        withLoading(BackendClient.backupProfile()).catch((e) =>
            setBackupError(String(e)),
        );
    };

    const restore = () => {
        setConfirmingRestore(false);
        setBackupError(null);
        // On success the app restarts on the restored data, so only a cancel or a failure resolves
        withLoading(BackendClient.restoreProfile()).catch((e) =>
            setBackupError(String(e)),
        );
    };

    const newTrimmed = newName.trim();
    const newValid = PROFILE_NAME_PATTERN.test(newTrimmed);

    const create = () => {
        setCreateError(null);
        withLoading(BackendClient.createProfile(newTrimmed))
            .then(() => {
                setNewName("");
                refreshProfiles();
            })
            .catch((e) => setCreateError(String(e)));
    };

    const createHelperText = () => {
        if (createError) return createError;
        if (!newValid && newTrimmed) return translate("profile_name_invalid");
        return " ";
    };

    const helperText = () => {
        if (error) return error;
        if (!valid && trimmed) return translate("profile_name_invalid");
        if (changed && valid) return translate("profile_rename_restart");
        return " ";
    };

    return (
        <Modal
            onClose={onClose}
            header={<span>{translate("profiles")}</span>}
            body={
                <>
                    <fieldset>
                        <legend>{translate("profile")}</legend>
                        <table>
                            <colgroup>
                                <col className="col-250"></col>
                                <col className="col-200"></col>
                            </colgroup>
                            <tbody>
                                <tr>
                                    <td style={{ verticalAlign: "top" }}>
                                        {translate("switch_profile")}
                                    </td>
                                    <td>
                                        <Select
                                            size="small"
                                            fullWidth
                                            value={
                                                profiles.includes(currentName)
                                                    ? currentName
                                                    : ""
                                            }
                                            disabled={profiles.length < 2}
                                            onChange={(e) =>
                                                switchProfile(e.target.value)
                                            }
                                        >
                                            {profiles.map((profile) => (
                                                <MenuItem
                                                    key={profile}
                                                    value={profile}
                                                >
                                                    {profile}
                                                </MenuItem>
                                            ))}
                                        </Select>
                                        {switchError && (
                                            <FormHelperText error>
                                                {switchError}
                                            </FormHelperText>
                                        )}
                                    </td>
                                </tr>
                                <tr>
                                    <td style={{ verticalAlign: "top" }}>
                                        {translate("name")}
                                    </td>
                                    <td>
                                        <TextField
                                            size="small"
                                            fullWidth
                                            value={name}
                                            error={
                                                !!error || (!valid && !!trimmed)
                                            }
                                            helperText={helperText()}
                                            onChange={(e) => {
                                                setName(e.target.value);
                                                setError(null);
                                            }}
                                            slotProps={{
                                                htmlInput: {
                                                    onKeyDown: (
                                                        e: KeyboardEvent,
                                                    ) => {
                                                        if (
                                                            e.key == "Enter" &&
                                                            valid &&
                                                            changed
                                                        )
                                                            rename();
                                                    },
                                                },
                                            }}
                                        />
                                    </td>
                                </tr>
                                <tr>
                                    <td></td>
                                    <td>
                                        <Button
                                            variant="contained"
                                            className="full-width-button"
                                            disabled={!valid || !changed}
                                            onClick={rename}
                                        >
                                            {translate("apply")}
                                        </Button>
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </fieldset>
                    <br />
                    <fieldset>
                        <legend>{translate("new_profile")}</legend>
                        <table>
                            <colgroup>
                                <col className="col-250"></col>
                                <col className="col-200"></col>
                            </colgroup>
                            <tbody>
                                <tr>
                                    <td style={{ verticalAlign: "top" }}>
                                        {translate("name")}
                                    </td>
                                    <td>
                                        <TextField
                                            size="small"
                                            fullWidth
                                            value={newName}
                                            error={
                                                !!createError ||
                                                (!newValid && !!newTrimmed)
                                            }
                                            helperText={createHelperText()}
                                            onChange={(e) => {
                                                setNewName(e.target.value);
                                                setCreateError(null);
                                            }}
                                            slotProps={{
                                                htmlInput: {
                                                    onKeyDown: (
                                                        e: KeyboardEvent,
                                                    ) => {
                                                        if (
                                                            e.key == "Enter" &&
                                                            newValid
                                                        )
                                                            create();
                                                    },
                                                },
                                            }}
                                        />
                                    </td>
                                </tr>
                                <tr>
                                    <td></td>
                                    <td>
                                        <Button
                                            variant="contained"
                                            className="full-width-button"
                                            disabled={!newValid}
                                            onClick={create}
                                        >
                                            {translate("create")}
                                        </Button>
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </fieldset>
                    <br />
                    <fieldset>
                        <legend>{translate("backup")}</legend>
                        <table>
                            <colgroup>
                                <col className="col-250"></col>
                                <col className="col-200"></col>
                            </colgroup>
                            <tbody>
                                <tr>
                                    <td>{translate("backup_save")}</td>
                                    <td>
                                        <Button
                                            variant="contained"
                                            className="full-width-button"
                                            onClick={backup}
                                        >
                                            {translate("save")}
                                        </Button>
                                    </td>
                                </tr>
                                <tr>
                                    <td style={{ verticalAlign: "top" }}>
                                        {translate("backup_restore")}
                                    </td>
                                    <td>
                                        <Button
                                            variant="contained"
                                            color="error"
                                            className="full-width-button"
                                            onClick={() =>
                                                setConfirmingRestore(true)
                                            }
                                        >
                                            {translate("restore")}
                                        </Button>
                                        {backupError && (
                                            <FormHelperText error>
                                                {backupError}
                                            </FormHelperText>
                                        )}
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </fieldset>
                    {confirmingRestore && (
                        <ConfirmDialog
                            title="backup_restore"
                            message="confirm_backup_restore"
                            confirmLabel="restore"
                            onConfirm={restore}
                            onCancel={() => setConfirmingRestore(false)}
                        />
                    )}
                </>
            }
        />
    );
}
