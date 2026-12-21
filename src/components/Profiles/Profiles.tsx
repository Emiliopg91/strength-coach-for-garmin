import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import {
    AiProviderInfo,
    AssistantMemoryItem,
    DailyActivity,
    Effort,
    Gender,
    ProviderId,
    SettingKey,
    UserKey,
    WeightGoal,
} from "@/utils/backend/models";
import { BodyMetricsUtils } from "@/utils/BodyMetricsUtils";
import { BackendClient } from "@/utils/backend/client";
import {
    KeyboardEvent,
    useContext,
    useEffect,
    useEffectEvent,
    useState,
} from "react";
import DeleteIcon from "@mui/icons-material/Delete";
import ExpandMoreIcon from "@mui/icons-material/ExpandMore";
import {
    Accordion,
    AccordionDetails,
    AccordionSummary,
    Button,
    FormHelperText,
    IconButton,
    InputAdornment,
    MenuItem,
    Select,
    Switch,
    TextField,
} from "@mui/material";
import { DatePicker } from "@mui/x-date-pickers/DatePicker";
import { format, isValid, parseISO } from "date-fns";
import { ConfirmDialog } from "@/components/Dialogs/ConfirmDialog";
import { Modal } from "@/components/Dialogs/Modal";
import "@/styles/Profiles/Profiles.css";

type Props = {
    onClose: () => void;
};

// Same range the backend accepts, in meters
const MIN_HEIGHT = 0.5;
const MAX_HEIGHT = 2.5;

// Same rule the backend checks: the name is used as a folder and keyring key
const PROFILE_NAME_PATTERN = /^[A-Za-z0-9_-][A-Za-z0-9._-]*$/;

export function Profiles({ onClose }: Props) {
    const { translate, formatNumber, getWeightUnit, settings, updateSettings } =
        useContext(I18nSettingsContext);
    const { user, updateUser, connectUser } = useContext(AppContext);
    const withLoading = useLoadingTask();

    const [syncOnStart, setSyncOnStart] = useState(settings.syncOnStart);
    const [aiProvider, setAiProvider] = useState(settings.aiProvider);
    const [aiModel, setAiModel] = useState(settings.aiModel);
    const [aiEffort, setAiEffort] = useState(settings.aiEffort);
    const [aiProviders, setAiProviders] = useState<AiProviderInfo[]>([]);
    const [memories, setMemories] = useState<AssistantMemoryItem[]>([]);

    const aiProviderInfo = aiProviders.find((p) => p.id === aiProvider);
    // A model the provider doesn't offer stands for its default one, the first
    const shownAiModel = aiProviderInfo?.models.includes(aiModel)
        ? aiModel
        : (aiProviderInfo?.models[0] ?? "");

    const loadAiProviders = useEffectEvent(() => {
        void BackendClient.getAiProviders().then(setAiProviders);
        BackendClient.getAssistantMemories()
            .then(setMemories)
            .catch(() => console.warn("Could not load the assistant memories"));
    });

    const forgetMemory = (id: number) => {
        withLoading(BackendClient.deleteAssistantMemory(id)).then(() =>
            setMemories((previous) => previous.filter((m) => m.id !== id)),
        );
    };

    useEffect(() => {
        loadAiProviders();
    }, []);

    const updateSyncOnStart = (value: boolean) => {
        withLoading(
            BackendClient.updateSettingsValue(
                SettingKey.SyncOnStart,
                value ? "true" : "false",
            ),
        ).then(() => {
            setSyncOnStart(value);
            updateSettings({ syncOnStart: value });
        });
    };

    const updateAiProvider = (value: ProviderId | null) => {
        withLoading(
            BackendClient.updateSettingsValue(
                SettingKey.AiProvider,
                value ?? "",
            ),
        ).then(() => {
            setAiProvider(value);
            updateSettings({ aiProvider: value });
        });
    };

    const updateAiModel = (value: string) => {
        withLoading(
            BackendClient.updateSettingsValue(SettingKey.AiModel, value),
        ).then(() => {
            setAiModel(value);
            updateSettings({ aiModel: value });
        });
    };

    const updateAiEffort = (value: Effort) => {
        withLoading(
            BackendClient.updateSettingsValue(SettingKey.AiEffort, value),
        ).then(() => {
            setAiEffort(value);
            updateSettings({ aiEffort: value });
        });
    };

    const connectLogin = () => {
        withLoading(BackendClient.connectLogin());
    };

    const connectLogout = () => {
        withLoading(BackendClient.connectLogout());
    };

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

    const updateWeightGoal = (weightGoal: WeightGoal) => {
        withLoading(
            BackendClient.updateUserValue(UserKey.WeightGoal, weightGoal),
        ).then(() => updateUser({ weightGoal }));
    };

    // Half a kg or a pound a week, a quarter or an eighth, in the weight unit of the settings
    const weightGoalLabel = (goal: WeightGoal) => {
        const change = BodyMetricsUtils.weeklyChange(goal, settings.weightUnit);
        if (change == 0) {
            return translate("weight_goal_maintain");
        }
        const abs = Math.abs(change);
        const decimals = abs.toString().split(".")[1]?.length ?? 0;
        const amount = `${formatNumber(abs, decimals)} ${getWeightUnit()}`;
        return translate(change < 0 ? "weight_goal_lose" : "weight_goal_gain", [
            amount,
        ]);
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
                                    <td className="profiles-label">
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
                                    <td className="profiles-label">
                                        {translate("new_profile")}
                                    </td>
                                    <td>
                                        <div className="field-row">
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
                                                className="field-button"
                                            >
                                                {translate("create")}
                                            </Button>
                                        </div>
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
                                    <td className="profiles-label">
                                        {translate("name")}
                                    </td>
                                    <td>
                                        <div className="field-row">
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
                                                className="field-button"
                                            >
                                                {translate("apply")}
                                            </Button>
                                        </div>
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
                                        <div className="field-row">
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
                                                className="field-button"
                                            >
                                                {translate("apply")}
                                            </Button>
                                        </div>
                                    </td>
                                </tr>
                                <tr>
                                    <td>{translate("height")}</td>
                                    <td>
                                        <div className="field-row">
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
                                                className="field-button"
                                            >
                                                {translate("apply")}
                                            </Button>
                                        </div>
                                    </td>
                                </tr>
                                <tr>
                                    <td>{translate("weight_goal")}</td>
                                    <td>
                                        <Select
                                            size="small"
                                            fullWidth
                                            value={user.weightGoal}
                                            onChange={(e) =>
                                                updateWeightGoal(e.target.value)
                                            }
                                        >
                                            {Object.values(WeightGoal).map(
                                                (goal) => (
                                                    <MenuItem
                                                        key={goal}
                                                        value={goal}
                                                    >
                                                        {weightGoalLabel(goal)}
                                                    </MenuItem>
                                                ),
                                            )}
                                        </Select>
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
                        <legend>Garmin Connect</legend>
                        <table>
                            <colgroup>
                                <col className="col-250"></col>
                                <col className="col-280"></col>
                            </colgroup>
                            <tbody>
                                <tr>
                                    <td>
                                        {connectUser ?? translate("account")}
                                    </td>
                                    <td>
                                        <Button
                                            variant="contained"
                                            className="full-width-button"
                                            onClick={
                                                connectUser
                                                    ? connectLogout
                                                    : connectLogin
                                            }
                                        >
                                            {translate(
                                                connectUser
                                                    ? "logout"
                                                    : "login",
                                            )}
                                        </Button>
                                    </td>
                                </tr>
                                <tr>
                                    <td>{translate("sync_on_start")}</td>
                                    <td>
                                        <Switch
                                            checked={syncOnStart}
                                            disabled={!connectUser}
                                            onChange={(e) =>
                                                updateSyncOnStart(
                                                    e.target.checked,
                                                )
                                            }
                                            slotProps={{
                                                input: {
                                                    "aria-label":
                                                        translate(
                                                            "sync_on_start",
                                                        ),
                                                },
                                            }}
                                        />
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </fieldset>
                    <br />
                    <fieldset>
                        <legend>{translate("assistant")}</legend>
                        <table>
                            <colgroup>
                                <col className="col-250"></col>
                                <col className="col-280"></col>
                            </colgroup>
                            <tbody>
                                <tr>
                                    <td>{translate("ai_provider")}</td>
                                    <td>
                                        <Select
                                            size="small"
                                            fullWidth
                                            value={aiProvider ?? ""}
                                            displayEmpty
                                            onChange={(e) => {
                                                const value: string =
                                                    e.target.value;
                                                updateAiProvider(
                                                    value === ""
                                                        ? null
                                                        : (value as ProviderId),
                                                );
                                            }}
                                        >
                                            <MenuItem value="">
                                                {translate("ai_provider_off")}
                                            </MenuItem>
                                            {aiProviders.map((p) => (
                                                <MenuItem
                                                    key={p.id}
                                                    value={p.id}
                                                >
                                                    {p.name}
                                                </MenuItem>
                                            ))}
                                        </Select>
                                    </td>
                                </tr>
                                {aiProvider && aiProviderInfo && (
                                    <>
                                        {!aiProviderInfo.ready && (
                                            <tr>
                                                <td colSpan={2}>
                                                    <small>
                                                        {translate(
                                                            "ai_claude_code_missing",
                                                        )}
                                                    </small>
                                                </td>
                                            </tr>
                                        )}
                                        <tr>
                                            <td>{translate("model")}</td>
                                            <td>
                                                <Select
                                                    size="small"
                                                    fullWidth
                                                    value={shownAiModel}
                                                    onChange={(e) =>
                                                        updateAiModel(
                                                            e.target.value,
                                                        )
                                                    }
                                                >
                                                    {aiProviderInfo.models.map(
                                                        (m) => (
                                                            <MenuItem
                                                                key={m}
                                                                value={m}
                                                            >
                                                                {m}
                                                            </MenuItem>
                                                        ),
                                                    )}
                                                </Select>
                                            </td>
                                        </tr>
                                        <tr>
                                            <td>{translate("ai_effort")}</td>
                                            <td>
                                                <Select
                                                    size="small"
                                                    fullWidth
                                                    value={aiEffort}
                                                    onChange={(e) =>
                                                        updateAiEffort(
                                                            e.target
                                                                .value as Effort,
                                                        )
                                                    }
                                                >
                                                    <MenuItem
                                                        value={Effort.Low}
                                                    >
                                                        {translate(
                                                            "ai_effort_low",
                                                        )}
                                                    </MenuItem>
                                                    <MenuItem
                                                        value={Effort.Medium}
                                                    >
                                                        {translate(
                                                            "ai_effort_medium",
                                                        )}
                                                    </MenuItem>
                                                    <MenuItem
                                                        value={Effort.High}
                                                    >
                                                        {translate(
                                                            "ai_effort_high",
                                                        )}
                                                    </MenuItem>
                                                </Select>
                                            </td>
                                        </tr>
                                    </>
                                )}
                            </tbody>
                        </table>
                        {aiProvider && (
                            <Accordion
                                disableGutters
                                className="collapsible-panel profiles-memory-panel"
                            >
                                <AccordionSummary
                                    expandIcon={<ExpandMoreIcon />}
                                    className="collapsible-summary"
                                >
                                    <b>
                                        {translate("assistant_memory")} (
                                        {memories.length})
                                    </b>
                                </AccordionSummary>
                                <AccordionDetails>
                                    {memories.length == 0 && (
                                        <small>
                                            {translate(
                                                "assistant_memory_empty",
                                            )}
                                        </small>
                                    )}
                                    {memories.map((memory) => (
                                        <div
                                            key={memory.id}
                                            className="profiles-memory"
                                        >
                                            <span>{memory.text}</span>
                                            <IconButton
                                                size="small"
                                                aria-label={translate(
                                                    "assistant_memory_forget",
                                                )}
                                                title={translate(
                                                    "assistant_memory_forget",
                                                )}
                                                onClick={() =>
                                                    forgetMemory(memory.id)
                                                }
                                            >
                                                <DeleteIcon fontSize="small" />
                                            </IconButton>
                                        </div>
                                    ))}
                                </AccordionDetails>
                            </Accordion>
                        )}
                    </fieldset>
                    <br />
                    <fieldset>
                        <legend>{translate("backup")}</legend>
                        <div className="profiles-backup">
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
                        </div>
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
