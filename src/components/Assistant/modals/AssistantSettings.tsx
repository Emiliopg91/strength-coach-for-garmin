import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import {
    AiProviderInfo,
    AssistantMemoryItem,
    Effort,
    ProviderId,
    SettingKey,
} from "@/utils/backend/models";
import {
    Accordion,
    AccordionDetails,
    AccordionSummary,
    IconButton,
    MenuItem,
    Select,
} from "@mui/material";
import DeleteIcon from "@mui/icons-material/Delete";
import ExpandMoreIcon from "@mui/icons-material/ExpandMore";
import { useContext, useEffect, useEffectEvent, useState } from "react";
import { Modal } from "@/components/Dialogs/Modal";

type Props = {
    /** Providers the assistant can use. */
    providers: AiProviderInfo[];
    onClose: () => void;
};

/** Provider, model and effort of the assistant, and what it remembers of the user. */
export function AssistantSettings({ providers, onClose }: Props) {
    const { translate, settings, updateSettings } =
        useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [memories, setMemories] = useState<AssistantMemoryItem[]>([]);

    const provider = providers.find((p) => p.id === settings.aiProvider);
    // A model the provider doesn't offer stands for its default one, the first
    const shownModel =
        provider && provider.models.includes(settings.aiModel)
            ? settings.aiModel
            : (provider?.models[0] ?? "");

    const loadMemories = useEffectEvent(() => {
        BackendClient.getAssistantMemories()
            .then(setMemories)
            .catch(() => console.warn("Could not load the assistant memories"));
    });

    useEffect(() => {
        loadMemories();
    }, []);

    const updateProvider = (value: ProviderId | null) => {
        withLoading(
            BackendClient.updateSettingsValue(
                SettingKey.AiProvider,
                value ?? "",
            ),
        ).then(() => updateSettings({ aiProvider: value }));
    };

    // The conversation so far is kept
    const updateModel = (value: string) => {
        withLoading(
            BackendClient.updateSettingsValue(SettingKey.AiModel, value),
        ).then(() => updateSettings({ aiModel: value }));
    };

    const updateEffort = (value: Effort) => {
        withLoading(
            BackendClient.updateSettingsValue(SettingKey.AiEffort, value),
        ).then(() => updateSettings({ aiEffort: value }));
    };

    const forgetMemory = (id: number) => {
        withLoading(BackendClient.deleteAssistantMemory(id)).then(() =>
            setMemories((previous) => previous.filter((m) => m.id !== id)),
        );
    };

    return (
        <Modal
            onClose={onClose}
            header={<span>{translate("assistant_settings")}</span>}
            body={
                <>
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
                                        value={settings.aiProvider ?? ""}
                                        displayEmpty
                                        onChange={(e) => {
                                            const value: string =
                                                e.target.value;
                                            updateProvider(
                                                value === ""
                                                    ? null
                                                    : (value as ProviderId),
                                            );
                                        }}
                                    >
                                        <MenuItem value="">
                                            {translate("ai_provider_off")}
                                        </MenuItem>
                                        {providers.map((p) => (
                                            <MenuItem key={p.id} value={p.id}>
                                                {p.name}
                                            </MenuItem>
                                        ))}
                                    </Select>
                                </td>
                            </tr>
                            {provider && !provider.ready && (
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
                            {provider && (
                                <>
                                    <tr>
                                        <td>{translate("model")}</td>
                                        <td>
                                            <Select
                                                size="small"
                                                fullWidth
                                                value={shownModel}
                                                onChange={(e) =>
                                                    updateModel(e.target.value)
                                                }
                                            >
                                                {provider.models.map((m) => (
                                                    <MenuItem key={m} value={m}>
                                                        {m}
                                                    </MenuItem>
                                                ))}
                                            </Select>
                                        </td>
                                    </tr>
                                    <tr>
                                        <td>{translate("ai_effort")}</td>
                                        <td>
                                            <Select
                                                size="small"
                                                fullWidth
                                                value={settings.aiEffort}
                                                onChange={(e) =>
                                                    updateEffort(
                                                        e.target
                                                            .value as Effort,
                                                    )
                                                }
                                            >
                                                <MenuItem value={Effort.Low}>
                                                    {translate("ai_effort_low")}
                                                </MenuItem>
                                                <MenuItem value={Effort.Medium}>
                                                    {translate(
                                                        "ai_effort_medium",
                                                    )}
                                                </MenuItem>
                                                <MenuItem value={Effort.High}>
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
                    <Accordion
                        disableGutters
                        className="collapsible-panel assistant-memory-panel"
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
                                    {translate("assistant_memory_empty")}
                                </small>
                            )}
                            {memories.map((memory) => (
                                <div
                                    key={memory.id}
                                    className="assistant-memory"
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
                                        onClick={() => forgetMemory(memory.id)}
                                    >
                                        <DeleteIcon fontSize="small" />
                                    </IconButton>
                                </div>
                            ))}
                        </AccordionDetails>
                    </Accordion>
                </>
            }
        />
    );
}
