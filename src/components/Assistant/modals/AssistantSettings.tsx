import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import {
    AiProviderInfo,
    AssistantMemoryItem,
    Effort,
    ProviderId,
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
    /** All the providers, installed or not. */
    providers: AiProviderInfo[];
    onProvidersChange: (providers: AiProviderInfo[]) => void;
    onClose: () => void;
};

/** Provider, model and effort of the assistant, and what it remembers of the user. */
export function AssistantSettings({
    providers,
    onProvidersChange,
    onClose,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [memories, setMemories] = useState<AssistantMemoryItem[]>([]);

    const provider = providers.find((p) => p.active);
    // The one in use stays even if it was uninstalled, to tell it
    const selectable = providers.filter((p) => p.ready || p.active);

    const loadMemories = useEffectEvent(() => {
        BackendClient.getAssistantMemories()
            .then(setMemories)
            .catch(() => console.warn("Could not load the assistant memories"));
    });

    useEffect(() => {
        loadMemories();
    }, []);

    // Shows what is stored once `change` ends
    const saveProviders = (change: Promise<void>) => {
        withLoading(
            change
                .then(() => BackendClient.getAiProviders())
                .then(onProvidersChange),
        );
    };

    const selectProvider = (value: ProviderId | null) =>
        saveProviders(BackendClient.selectAiProvider(value));

    // The conversation so far is kept
    const updateProvider = (
        { id, model, effort }: AiProviderInfo,
        changes: { model?: string; effort?: Effort },
    ) =>
        saveProviders(
            BackendClient.updateAiProvider(
                id,
                changes.model ?? model,
                changes.effort ?? effort,
            ),
        );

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
                                        value={provider?.id ?? ""}
                                        displayEmpty
                                        onChange={(e) => {
                                            const value: string =
                                                e.target.value;
                                            selectProvider(
                                                value === ""
                                                    ? null
                                                    : (value as ProviderId),
                                            );
                                        }}
                                    >
                                        <MenuItem value="">
                                            {translate("ai_provider_off")}
                                        </MenuItem>
                                        {selectable.map((p) => (
                                            <MenuItem key={p.id} value={p.id}>
                                                {p.name}
                                            </MenuItem>
                                        ))}
                                    </Select>
                                </td>
                            </tr>
                            {selectable.length === 0 && (
                                <tr>
                                    <td colSpan={2}>
                                        <small>
                                            {translate("ai_provider_none", [
                                                providers
                                                    .map((p) => p.name)
                                                    .join(", "),
                                            ])}
                                        </small>
                                    </td>
                                </tr>
                            )}
                            {provider && !provider.ready && (
                                <tr>
                                    <td colSpan={2}>
                                        <small>
                                            {translate("ai_provider_missing", [
                                                provider.name,
                                            ])}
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
                                                value={provider.model}
                                                onChange={(e) =>
                                                    updateProvider(provider, {
                                                        model: e.target.value,
                                                    })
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
                                                value={provider.effort}
                                                onChange={(e) =>
                                                    updateProvider(provider, {
                                                        effort: e.target
                                                            .value as Effort,
                                                    })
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
