import { AppContext } from "@/context/AppContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BackendClient } from "@/utils/backend/client";
import {
    AppEnvironment,
    DistanceUnit,
    Languages,
    WeightUnit,
    SettingKey,
} from "@/utils/backend/models";
import { useContext, useState } from "react";
import { Button, MenuItem, Select, Switch } from "@mui/material";
import { Modal } from "@/components/Dialogs/Modal";

type Props = {
    onClose: () => void;
};

export function Settings({ onClose }: Props) {
    const { environment, connectUser } = useContext(AppContext);
    const withLoading = useLoadingTask();
    const { settings, updateSettings, translate, refreshTranslations } =
        useContext(I18nSettingsContext);

    const [weightUnit, setWeightUnit] = useState(settings.weightUnit);
    const [distanceUnit, setDistanceUnit] = useState(settings.distanceUnit);
    const [startOnBoot, setStartOnBoot] = useState(settings.startBoot);
    const [syncOnStart, setSyncOnStart] = useState(settings.syncOnStart);
    const [language, setLanguage] = useState(settings.language);

    const updateWeightUnit = (value: WeightUnit) => {
        withLoading(
            BackendClient.updateSettingsValue(SettingKey.WeightUnit, value),
        ).then(() => {
            setWeightUnit(value);
            updateSettings({ weightUnit: value });
        });
    };

    const updateDistanceUnit = (value: DistanceUnit) => {
        withLoading(
            BackendClient.updateSettingsValue(SettingKey.DistanceUnit, value),
        ).then(() => {
            setDistanceUnit(value);
            updateSettings({ distanceUnit: value });
        });
    };

    const updateStartOnBoot = (value: boolean) => {
        withLoading(
            BackendClient.updateSettingsValue(
                SettingKey.StartOnBoot,
                value ? "true" : "false",
            ),
        ).then(() => {
            setStartOnBoot(value);
            updateSettings({ startBoot: value });
        });
    };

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

    const updateLanguage = (value: Languages) => {
        withLoading(
            BackendClient.updateSettingsValue(SettingKey.Language, value),
        ).then(() => {
            setLanguage(value);
            updateSettings({ language: value });
            refreshTranslations();
        });
    };

    const connectLogin = () => {
        withLoading(BackendClient.connectLogin());
    };

    const connectLogout = () => {
        withLoading(BackendClient.connectLogout());
    };

    return (
        <>
            <Modal
                onClose={onClose}
                header={<span>{translate("settings")}</span>}
                body={
                    <>
                        <fieldset>
                            <legend>{translate("user_settings")}</legend>
                            <table>
                                <colgroup>
                                    <col className="col-250"></col>
                                    <col className="col-200"></col>
                                </colgroup>
                                <tbody>
                                    <tr>
                                        <td>{translate("language")}</td>
                                        <td>
                                            <Select
                                                size="small"
                                                fullWidth
                                                value={language}
                                                onChange={(e) =>
                                                    updateLanguage(
                                                        e.target
                                                            .value as Languages,
                                                    )
                                                }
                                            >
                                                <MenuItem
                                                    value={Languages.English}
                                                >
                                                    {translate("lang_en")}
                                                </MenuItem>
                                                <MenuItem
                                                    value={Languages.Spanish}
                                                >
                                                    {translate("lang_es")}
                                                </MenuItem>
                                            </Select>
                                        </td>
                                    </tr>
                                    <tr>
                                        <td>{translate("weight_unit")}</td>
                                        <td>
                                            <Select
                                                size="small"
                                                fullWidth
                                                value={weightUnit}
                                                onChange={(e) =>
                                                    updateWeightUnit(
                                                        e.target
                                                            .value as WeightUnit,
                                                    )
                                                }
                                            >
                                                <MenuItem
                                                    value={WeightUnit.Kilograms}
                                                >
                                                    {translate(
                                                        "weight_unit_kilograms",
                                                    )}
                                                </MenuItem>
                                                <MenuItem
                                                    value={WeightUnit.Pounds}
                                                >
                                                    {translate(
                                                        "weight_unit_pounds",
                                                    )}
                                                </MenuItem>
                                            </Select>
                                        </td>
                                    </tr>
                                    <tr>
                                        <td>{translate("distance_unit")}</td>
                                        <td>
                                            <Select
                                                size="small"
                                                fullWidth
                                                value={distanceUnit}
                                                onChange={(e) =>
                                                    updateDistanceUnit(
                                                        e.target
                                                            .value as DistanceUnit,
                                                    )
                                                }
                                            >
                                                <MenuItem
                                                    value={
                                                        DistanceUnit.Kilometers
                                                    }
                                                >
                                                    {translate(
                                                        "distance_unit_kilometers",
                                                    )}
                                                </MenuItem>
                                                <MenuItem
                                                    value={DistanceUnit.Miles}
                                                >
                                                    {translate(
                                                        "distance_unit_miles",
                                                    )}
                                                </MenuItem>
                                            </Select>
                                        </td>
                                    </tr>
                                </tbody>
                            </table>
                        </fieldset>
                        <br />
                        <fieldset>
                            <legend>{translate("application")}</legend>
                            <table>
                                <colgroup>
                                    <col className="col-250"></col>
                                    <col className="col-200"></col>
                                </colgroup>
                                <tbody>
                                    <tr>
                                        <td>{translate("start_on_boot")}</td>
                                        <td>
                                            <Select
                                                size="small"
                                                fullWidth
                                                value={
                                                    startOnBoot
                                                        ? "true"
                                                        : "false"
                                                }
                                                onChange={(e) =>
                                                    updateStartOnBoot(
                                                        e.target.value ===
                                                            "true",
                                                    )
                                                }
                                                disabled={
                                                    environment ==
                                                    AppEnvironment.Debug
                                                }
                                            >
                                                <MenuItem value="false">
                                                    {translate(
                                                        "start_on_boot_false",
                                                    )}
                                                </MenuItem>
                                                <MenuItem value="true">
                                                    {translate(
                                                        "start_on_boot_true",
                                                    )}
                                                </MenuItem>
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
                                    <col className="col-200"></col>
                                </colgroup>
                                <tbody>
                                    <tr>
                                        <td>
                                            {connectUser ??
                                                translate("account")}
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
                    </>
                }
            />
        </>
    );
}
