import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { DailyActivity, Gender, UserKey } from "@/utils/backend/models";
import { BackendClient } from "@/utils/backend/client";
import { KeyboardEvent, useContext, useEffect, useState } from "react";
import {
    Box,
    Button,
    FormHelperText,
    InputAdornment,
    MenuItem,
    Select,
    TextField,
} from "@mui/material";
import { DatePicker } from "@mui/x-date-pickers/DatePicker";
import { format, isValid, parseISO } from "date-fns";
import { ConfirmDialog } from "@/components/Dialogs/ConfirmDialog";
import { Modal } from "@/components/Dialogs/Modal";

type Props = {
    onClose: () => void;
};

// Same range the backend accepts, in meters
const MIN_HEIGHT = 0.5;
const MAX_HEIGHT = 2.5;

// Same range the backend accepts, in kilograms
const MIN_TARGET = 20;
const MAX_TARGET = 400;

// Same rule the backend checks: the name is used as a folder and keyring key
const PROFILE_NAME_PATTERN = /^[A-Za-z0-9_-][A-Za-z0-9._-]*$/;

export function Profiles({ onClose }: Props) {
    const { translate, fromKg, toKg, getWeightUnit } =
        useContext(I18nSettingsContext);
    const { user, updateUser } = useContext(AppContext);
    const withLoading = useLoadingTask();

    const [birthDate, setBirthDate] = useState<Date | null>(() =>
        user.birthDate ? parseISO(user.birthDate) : null,
    );

    // A whole date not in the future, or nothing
    const birthDateValid =
        birthDate == null || (isValid(birthDate) && birthDate <= new Date());
    const birthDateValue =
        birthDate != null && birthDateValid
            ? format(birthDate, "yyyy-MM-dd")
            : null;
    const birthDateChanged = birthDateValue != user.birthDate;

    const saveBirthDate = () => {
        withLoading(
            BackendClient.updateUserValue(
                UserKey.BirthDate,
                birthDateValue ?? "",
            ),
        ).then(() => updateUser({ birthDate: birthDateValue }));
    };

    // Shown in meters, stored in centimeters
    const [height, setHeight] = useState(
        user.height == null ? "" : (user.height / 100).toString(),
    );
    const heightMeters = height.trim() == "" ? null : Number(height);
    const heightValid =
        heightMeters == null ||
        (heightMeters >= MIN_HEIGHT && heightMeters <= MAX_HEIGHT);

    const heightValue =
        heightMeters == null ? null : Math.round(heightMeters * 100);
    const heightChanged = heightValue != user.height;

    const saveHeight = () => {
        withLoading(
            BackendClient.updateUserValue(
                UserKey.Height,
                heightValue?.toString() ?? "",
            ),
        ).then(() => updateUser({ height: heightValue }));
    };

    const updateGender = (gender: Gender) => {
        withLoading(BackendClient.updateUserValue(UserKey.Gender, gender)).then(
            () => updateUser({ gender }),
        );
    };

    // Shown in the weight unit of the settings, stored in kilograms
    const shownTarget =
        user.targetWeight == null
            ? ""
            : (Math.round(fromKg(user.targetWeight) * 10) / 10).toString();
    const [target, setTarget] = useState(shownTarget);
    const targetKg =
        target.trim() == ""
            ? null
            : Math.round(toKg(Number(target)) * 100) / 100;
    const targetValid =
        targetKg == null || (targetKg >= MIN_TARGET && targetKg <= MAX_TARGET);
    const targetChanged = target.trim() != shownTarget;

    const saveTarget = () => {
        withLoading(
            BackendClient.updateUserValue(
                UserKey.TargetWeight,
                targetKg?.toString() ?? "",
            ),
        ).then(() => updateUser({ targetWeight: targetKg }));
    };

    const updateDailyActivity = (dailyActivity: DailyActivity) => {
        withLoading(
            BackendClient.updateUserValue(UserKey.DailyActivity, dailyActivity),
        ).then(() => updateUser({ dailyActivity }));
    };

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
        return undefined;
    };

    const helperText = () => {
        if (error) return error;
        if (!valid && trimmed) return translate("profile_name_invalid");
        if (changed && valid) return translate("profile_rename_restart");
        return undefined;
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
                                <col className="col-280"></col>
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
                                        {translate("new_profile")}
                                    </td>
                                    <td>
                                        <Box
                                            sx={{
                                                display: "flex",
                                                gap: 1,
                                                alignItems: "flex-start",
                                            }}
                                        >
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
                                                                e.key ==
                                                                    "Enter" &&
                                                                newValid
                                                            )
                                                                create();
                                                        },
                                                    },
                                                }}
                                            />
                                            <Button
                                                variant="contained"
                                                disabled={!newValid}
                                                onClick={create}
                                                sx={{
                                                    flexShrink: 0,
                                                    height: 40,
                                                }}
                                            >
                                                {translate("create")}
                                            </Button>
                                        </Box>
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </fieldset>
                    <br />
                    <fieldset>
                        <legend>{translate("user_data")}</legend>
                        <table>
                            <colgroup>
                                <col className="col-250"></col>
                                <col className="col-280"></col>
                            </colgroup>
                            <tbody>
                                <tr>
                                    <td style={{ verticalAlign: "top" }}>
                                        {translate("name")}
                                    </td>
                                    <td>
                                        <Box
                                            sx={{
                                                display: "flex",
                                                gap: 1,
                                                alignItems: "flex-start",
                                            }}
                                        >
                                            <TextField
                                                size="small"
                                                fullWidth
                                                value={name}
                                                error={
                                                    !!error ||
                                                    (!valid && !!trimmed)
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
                                                                e.key ==
                                                                    "Enter" &&
                                                                valid &&
                                                                changed
                                                            )
                                                                rename();
                                                        },
                                                    },
                                                }}
                                            />
                                            <Button
                                                variant="contained"
                                                disabled={!valid || !changed}
                                                onClick={rename}
                                                sx={{
                                                    flexShrink: 0,
                                                    height: 40,
                                                }}
                                            >
                                                {translate("apply")}
                                            </Button>
                                        </Box>
                                    </td>
                                </tr>
                                <tr>
                                    <td>{translate("gender")}</td>
                                    <td>
                                        <Select
                                            size="small"
                                            fullWidth
                                            value={user.gender ?? ""}
                                            onChange={(e) =>
                                                updateGender(
                                                    e.target.value as Gender,
                                                )
                                            }
                                        >
                                            <MenuItem value={Gender.Male}>
                                                {translate("gender_male")}
                                            </MenuItem>
                                            <MenuItem value={Gender.Female}>
                                                {translate("gender_female")}
                                            </MenuItem>
                                        </Select>
                                    </td>
                                </tr>
                                <tr>
                                    <td>{translate("birth_date")}</td>
                                    <td>
                                        <Box
                                            sx={{
                                                display: "flex",
                                                gap: 1,
                                                alignItems: "flex-start",
                                            }}
                                        >
                                            <DatePicker
                                                value={birthDate}
                                                maxDate={new Date()}
                                                onChange={setBirthDate}
                                                slotProps={{
                                                    field: { clearable: true },
                                                    textField: {
                                                        size: "small",
                                                        fullWidth: true,
                                                    },
                                                }}
                                            />
                                            <Button
                                                variant="contained"
                                                disabled={
                                                    !birthDateValid ||
                                                    !birthDateChanged
                                                }
                                                onClick={saveBirthDate}
                                                sx={{
                                                    flexShrink: 0,
                                                    height: 40,
                                                }}
                                            >
                                                {translate("apply")}
                                            </Button>
                                        </Box>
                                    </td>
                                </tr>
                                <tr>
                                    <td>{translate("height")}</td>
                                    <td>
                                        <Box
                                            sx={{
                                                display: "flex",
                                                gap: 1,
                                                alignItems: "flex-start",
                                            }}
                                        >
                                            <TextField
                                                type="number"
                                                size="small"
                                                fullWidth
                                                value={height}
                                                error={!heightValid}
                                                onChange={(e) =>
                                                    setHeight(e.target.value)
                                                }
                                                slotProps={{
                                                    htmlInput: {
                                                        onKeyDown: (
                                                            e: KeyboardEvent,
                                                        ) => {
                                                            if (
                                                                e.key ==
                                                                    "Enter" &&
                                                                heightValid &&
                                                                heightChanged
                                                            )
                                                                saveHeight();
                                                        },
                                                        className: "no-spinner",
                                                        inputMode: "decimal",
                                                        min: MIN_HEIGHT,
                                                        max: MAX_HEIGHT,
                                                        step: 0.01,
                                                    },
                                                    input: {
                                                        endAdornment: (
                                                            <InputAdornment position="end">
                                                                m
                                                            </InputAdornment>
                                                        ),
                                                    },
                                                }}
                                            />
                                            <Button
                                                variant="contained"
                                                disabled={
                                                    !heightValid ||
                                                    !heightChanged
                                                }
                                                onClick={saveHeight}
                                                sx={{
                                                    flexShrink: 0,
                                                    height: 40,
                                                }}
                                            >
                                                {translate("apply")}
                                            </Button>
                                        </Box>
                                    </td>
                                </tr>
                                <tr>
                                    <td>{translate("target_weight")}</td>
                                    <td>
                                        <Box
                                            sx={{
                                                display: "flex",
                                                gap: 1,
                                                alignItems: "flex-start",
                                            }}
                                        >
                                            <TextField
                                                type="number"
                                                size="small"
                                                fullWidth
                                                value={target}
                                                error={!targetValid}
                                                onChange={(e) =>
                                                    setTarget(e.target.value)
                                                }
                                                slotProps={{
                                                    htmlInput: {
                                                        onKeyDown: (
                                                            e: KeyboardEvent,
                                                        ) => {
                                                            if (
                                                                e.key ==
                                                                    "Enter" &&
                                                                targetValid &&
                                                                targetChanged
                                                            )
                                                                saveTarget();
                                                        },
                                                        className: "no-spinner",
                                                        inputMode: "decimal",
                                                        step: 0.1,
                                                    },
                                                    input: {
                                                        endAdornment: (
                                                            <InputAdornment position="end">
                                                                {getWeightUnit()}
                                                            </InputAdornment>
                                                        ),
                                                    },
                                                }}
                                            />
                                            <Button
                                                variant="contained"
                                                disabled={
                                                    !targetValid ||
                                                    !targetChanged
                                                }
                                                onClick={saveTarget}
                                                sx={{
                                                    flexShrink: 0,
                                                    height: 40,
                                                }}
                                            >
                                                {translate("apply")}
                                            </Button>
                                        </Box>
                                    </td>
                                </tr>
                                <tr>
                                    <td>{translate("daily_activity")}</td>
                                    <td>
                                        <Select
                                            size="small"
                                            fullWidth
                                            value={user.dailyActivity}
                                            onChange={(e) =>
                                                updateDailyActivity(
                                                    e.target.value,
                                                )
                                            }
                                        >
                                            {Object.values(DailyActivity).map(
                                                (level) => (
                                                    <MenuItem
                                                        key={level}
                                                        value={level}
                                                    >
                                                        {translate(
                                                            `daily_activity_${level.toLowerCase()}`,
                                                        )}
                                                    </MenuItem>
                                                ),
                                            )}
                                        </Select>
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </fieldset>
                    <br />
                    <fieldset>
                        <legend>{translate("backup")}</legend>
                        <Box sx={{ display: "flex", gap: 1 }}>
                            <Button
                                variant="contained"
                                fullWidth
                                onClick={backup}
                            >
                                {translate("save")}
                            </Button>
                            <Button
                                variant="contained"
                                color="error"
                                fullWidth
                                onClick={() => setConfirmingRestore(true)}
                            >
                                {translate("restore")}
                            </Button>
                        </Box>
                        {backupError && (
                            <FormHelperText error>{backupError}</FormHelperText>
                        )}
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
