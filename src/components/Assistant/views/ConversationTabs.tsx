import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import {
    Conversation,
    conversationTitle,
} from "@/utils/AssistantConversations";
import { CircularProgress, IconButton, Tooltip } from "@mui/material";
import AddIcon from "@mui/icons-material/Add";
import CloseIcon from "@mui/icons-material/Close";
import { useContext, useEffect, useRef } from "react";

type Props = {
    conversations: Conversation[];
    activeId: number;
    onSelect: (id: number) => void;
    onClose: (id: number) => void;
    onNew: () => void;
};

/** Tabs of the conversations with the assistant, with a button to start another. */
export function ConversationTabs({
    conversations,
    activeId,
    onSelect,
    onClose,
    onNew,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const activeRef = useRef<HTMLDivElement>(null);

    // The tabs scroll once they don't fit
    useEffect(() => {
        activeRef.current?.scrollIntoView({
            block: "nearest",
            inline: "nearest",
        });
    }, [activeId]);

    return (
        <div className="assistant-tabs">
            <div className="assistant-tab-list" role="tablist">
                {conversations.map((conversation) => {
                    const { id, pending } = conversation;
                    const active = id === activeId;
                    const title =
                        conversationTitle(conversation) ??
                        translate("assistant_new_conversation");
                    return (
                        <div
                            key={id}
                            ref={active ? activeRef : undefined}
                            className={
                                active
                                    ? "assistant-tab assistant-tab-active"
                                    : "assistant-tab"
                            }
                            // The middle button closes it, instead of starting to scroll
                            onMouseDown={(e) => {
                                if (e.button === 1) e.preventDefault();
                            }}
                            onAuxClick={(e) => {
                                if (e.button === 1) onClose(id);
                            }}
                        >
                            <button
                                type="button"
                                role="tab"
                                aria-selected={active}
                                className="assistant-tab-select"
                                title={title}
                                onClick={() => onSelect(id)}
                            >
                                {pending !== null && (
                                    <CircularProgress
                                        size={14}
                                        color="inherit"
                                    />
                                )}
                                <span className="assistant-tab-title">
                                    {title}
                                </span>
                            </button>
                            <IconButton
                                size="small"
                                onClick={() => onClose(id)}
                                aria-label={translate(
                                    "assistant_close_conversation",
                                )}
                            >
                                <CloseIcon sx={{ fontSize: 16 }} />
                            </IconButton>
                        </div>
                    );
                })}
            </div>
            <Tooltip title={translate("assistant_new_conversation")}>
                <IconButton
                    onClick={onNew}
                    aria-label={translate("assistant_new_conversation")}
                >
                    <AddIcon />
                </IconButton>
            </Tooltip>
        </div>
    );
}
