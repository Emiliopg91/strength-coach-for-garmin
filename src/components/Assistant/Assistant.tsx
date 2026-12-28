import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import {
    Conversation,
    Conversations,
    closeConversation,
    openConversation,
    suggestTitle,
    updateConversation,
} from "@/utils/AssistantConversations";
import { BackendClient } from "@/utils/backend/client";
import { AiProviderInfo } from "@/utils/backend/models";
import { Drawer, IconButton, Theme, Tooltip } from "@mui/material";
import { ThemeProvider } from "@mui/material/styles";
import CloseIcon from "@mui/icons-material/Close";
import DragIndicatorIcon from "@mui/icons-material/DragIndicator";
import PictureAsPdfIcon from "@mui/icons-material/PictureAsPdf";
import SettingsIcon from "@mui/icons-material/Settings";
import { PointerEvent, SetStateAction, useContext, useState } from "react";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { AssistantSettings } from "./modals/AssistantSettings";
import { ConversationTabs } from "./views/ConversationTabs";
import { ConversationView } from "./views/ConversationView";
import "@/styles/Assistant/Assistant.css";

type Props = {
    open: boolean;
    onClose: () => void;
    conversations: Conversations;
    onConversationsChange: (change: SetStateAction<Conversations>) => void;
    /** Providers the assistant can use. */
    providers: AiProviderInfo[];
    onProvidersChange: (providers: AiProviderInfo[]) => void;
};

/** Width the panel opens with, as a share of the window. */
const DEFAULT_WIDTH_RATIO = 0.67;
/** Narrowest the panel gets, as a share of the window. */
const MIN_WIDTH_RATIO = 0.5;
/** Widest the panel gets, as a share of the window. */
const MAX_WIDTH_RATIO = 0.9;

/** The dialogs and menus of the panel go over it, which is itself over the other dialogs. */
const panelTheme = (theme: Theme): Theme => ({
    ...theme,
    zIndex: { ...theme.zIndex, modal: 1320 },
});

/**
 * Side panel to talk with the AI assistant, in several conversations at once, each in a tab. It
 * stays mounted while closed, so they are kept until their tab or the app closes, as in the
 * backend.
 */
export function Assistant({
    open,
    onClose,
    conversations,
    onConversationsChange,
    providers,
    onProvidersChange,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const loadingTask = useLoadingTask();
    const [settingsOpened, setSettingsOpened] = useState(false);
    // Whether the panel is open and the focus trap of the drawer has settled
    const [entered, setEntered] = useState(false);
    // Width of the panel in pixels, changed by dragging its left edge; `null` until dragged, the
    // default one, which follows the window
    const [width, setWidth] = useState<number | null>(null);

    const { list, activeId } = conversations;
    const active = list.find((c) => c.id === activeId) ?? list[0];

    const providerInfo = providers.find((p) => p.active);
    // Why questions can't be asked, if they can't
    const unavailable = !providerInfo
        ? translate("assistant_off")
        : !providerInfo.ready
          ? translate("ai_provider_missing", [providerInfo.name])
          : null;

    const change = (
        id: number,
        update: (conversation: Conversation) => Partial<Conversation>,
    ) => {
        onConversationsChange((current) =>
            updateConversation(current, id, update),
        );
    };

    const close = (id: number) => {
        void BackendClient.closeAssistantConversation(id);
        onConversationsChange((current) => closeConversation(current, id));
    };

    const stop = (id: number) => {
        void BackendClient.cancelAssistant(id);
    };

    // The pointer is captured, so the drag goes on outside the edge until it is released
    const startResize = (e: PointerEvent<HTMLDivElement>) => {
        e.preventDefault();
        const edge = e.currentTarget;
        edge.setPointerCapture(e.pointerId);
        const move = (ev: globalThis.PointerEvent) => {
            const min = window.innerWidth * MIN_WIDTH_RATIO;
            const max = window.innerWidth * MAX_WIDTH_RATIO;
            setWidth(
                Math.round(
                    Math.min(
                        max,
                        Math.max(min, window.innerWidth - ev.clientX),
                    ),
                ),
            );
        };
        const end = () => {
            edge.removeEventListener("pointermove", move);
            edge.removeEventListener("pointerup", end);
            edge.removeEventListener("pointercancel", end);
        };
        edge.addEventListener("pointermove", move);
        edge.addEventListener("pointerup", end);
        edge.addEventListener("pointercancel", end);
    };

    const exportConversation = () => {
        loadingTask(
            BackendClient.exportAssistantConversation(
                active.exchanges.map((exchange) => ({
                    question: exchange.question,
                    subject: exchange.subject?.label ?? null,
                    answer: exchange.answer,
                    end: exchange.end,
                })),
            ),
        );
    };

    return (
        <Drawer
            className="assistant-drawer"
            anchor="right"
            open={open}
            // Escape stops the question being answered in the tab shown, if any, instead of closing the panel
            onClose={(_, reason) => {
                if (reason === "escapeKeyDown" && active.pending !== null) {
                    stop(active.id);
                } else {
                    onClose();
                }
            }}
            keepMounted
            slotProps={{
                transition: {
                    onEntered: () => setEntered(true),
                    onExit: () => setEntered(false),
                },
            }}
        >
            <ThemeProvider theme={panelTheme}>
                <div
                    className="assistant"
                    // The limits also hold when the window is resized afterwards
                    style={{
                        width: width ?? `${DEFAULT_WIDTH_RATIO * 100}vw`,
                        minWidth: `${MIN_WIDTH_RATIO * 100}vw`,
                        maxWidth: `${MAX_WIDTH_RATIO * 100}vw`,
                    }}
                >
                    <div
                        className="assistant-resize"
                        onPointerDown={startResize}
                        aria-hidden
                    >
                        <DragIndicatorIcon className="assistant-resize-grip" />
                    </div>
                    <div className="assistant-header">
                        <ConversationTabs
                            conversations={list}
                            activeId={active.id}
                            onSelect={(id) =>
                                onConversationsChange((current) => ({
                                    ...current,
                                    activeId: id,
                                }))
                            }
                            onClose={close}
                            onNew={() =>
                                onConversationsChange(openConversation)
                            }
                        />
                        <Tooltip title={translate("assistant_settings")}>
                            <IconButton
                                onClick={() => setSettingsOpened(true)}
                                aria-label={translate("assistant_settings")}
                            >
                                <SettingsIcon />
                            </IconButton>
                        </Tooltip>
                        <Tooltip title={translate("assistant_export")}>
                            <span>
                                <IconButton
                                    onClick={exportConversation}
                                    disabled={
                                        active.pending !== null ||
                                        active.exchanges.length === 0
                                    }
                                    aria-label={translate("assistant_export")}
                                >
                                    <PictureAsPdfIcon />
                                </IconButton>
                            </span>
                        </Tooltip>
                        <IconButton
                            onClick={onClose}
                            aria-label={translate("close")}
                        >
                            <CloseIcon />
                        </IconButton>
                    </div>

                    <div className="assistant-tab-panels">
                        {list.map((conversation) => (
                            <ConversationView
                                key={conversation.id}
                                conversation={conversation}
                                active={conversation.id === active.id}
                                focused={
                                    entered && conversation.id === active.id
                                }
                                unavailable={unavailable}
                                onChange={(update) =>
                                    change(conversation.id, update)
                                }
                                onTitle={(question, title) =>
                                    onConversationsChange((current) =>
                                        suggestTitle(
                                            current,
                                            conversation.id,
                                            question,
                                            title,
                                        ),
                                    )
                                }
                                onStop={() => stop(conversation.id)}
                            />
                        ))}
                    </div>
                </div>
                {settingsOpened && (
                    <AssistantSettings
                        providers={providers}
                        onProvidersChange={onProvidersChange}
                        onClose={() => setSettingsOpened(false)}
                    />
                )}
            </ThemeProvider>
        </Drawer>
    );
}
