import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { BackendClient } from "@/utils/backend/client";
import { BackendListener } from "@/utils/backend/listener";
import { AssistantReplyEnd } from "@/utils/backend/models";
import {
    CircularProgress,
    Drawer,
    IconButton,
    TextField,
    Tooltip,
} from "@mui/material";
import AddCommentIcon from "@mui/icons-material/AddComment";
import CloseIcon from "@mui/icons-material/Close";
import SendIcon from "@mui/icons-material/Send";
import StopIcon from "@mui/icons-material/Stop";
import { KeyboardEvent, useContext, useEffect, useRef, useState } from "react";
import Markdown, { Components } from "react-markdown";
import remarkGfm from "remark-gfm";
import "@/styles/Assistant/Assistant.css";

type Props = {
    open: boolean;
    onClose: () => void;
};

type Exchange = {
    question: string;
    answer: string;
    end: AssistantReplyEnd;
};

// A link would take the app's window away from it, so it only shows its text
const markdownComponents: Components = {
    a: ({ children, href }) => (
        <span className="assistant-link" title={href}>
            {children}
        </span>
    ),
};

/** A reply of the assistant, which writes Markdown. */
function Answer({ text }: { text: string }) {
    return (
        <Markdown remarkPlugins={[remarkGfm]} components={markdownComponents}>
            {text}
        </Markdown>
    );
}

/**
 * Side panel to talk with the AI assistant. It stays mounted while closed, so the conversation is
 * kept until a new one starts or the app closes, as in the backend.
 */
export function Assistant({ open, onClose }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const [exchanges, setExchanges] = useState<Exchange[]>([]);
    const [question, setQuestion] = useState("");
    // Question being answered, and the reply as it arrives
    const [pending, setPending] = useState<string | null>(null);
    const [streamed, setStreamed] = useState("");
    const bottomRef = useRef<HTMLDivElement>(null);

    useBackendEvent(BackendListener.onAssistantDelta, (text) => {
        setStreamed((current) => current + text);
    });

    useEffect(() => {
        bottomRef.current?.scrollIntoView({ block: "end" });
    }, [exchanges, streamed, pending]);

    const ask = () => {
        const asked = question.trim();
        if (asked === "" || pending !== null) return;
        setQuestion("");
        setPending(asked);
        setStreamed("");
        BackendClient.askAssistant(asked)
            .then((reply) => {
                // A stopped question is forgotten: it goes back to the field
                if (reply.end === AssistantReplyEnd.Cancelled) {
                    setQuestion(asked);
                } else {
                    setExchanges((current) => [
                        ...current,
                        { question: asked, answer: reply.text, end: reply.end },
                    ]);
                }
            })
            // The backend already notified the error; the question is kept to retry it
            .catch(() => setQuestion(asked))
            .finally(() => {
                setPending(null);
                setStreamed("");
            });
    };

    const stop = () => {
        void BackendClient.cancelAssistant();
    };

    const newConversation = () => {
        void BackendClient.resetAssistant().then(() => setExchanges([]));
    };

    const onKeyDown = (e: KeyboardEvent) => {
        if (e.key === "Enter" && !e.shiftKey) {
            e.preventDefault();
            ask();
        }
    };

    const endNote = (end: AssistantReplyEnd) => {
        switch (end) {
            case AssistantReplyEnd.Refused:
                return translate("assistant_refused");
            case AssistantReplyEnd.Truncated:
                return translate("assistant_truncated");
            default:
                return null;
        }
    };

    return (
        <Drawer anchor="right" open={open} onClose={onClose} keepMounted>
            <div className="assistant">
                <div className="assistant-header">
                    <span className="assistant-title">
                        {translate("assistant")}
                    </span>
                    <Tooltip title={translate("assistant_new_conversation")}>
                        <span>
                            <IconButton
                                onClick={newConversation}
                                disabled={
                                    pending !== null || exchanges.length === 0
                                }
                                aria-label={translate(
                                    "assistant_new_conversation",
                                )}
                            >
                                <AddCommentIcon />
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

                <div className="assistant-messages">
                    {exchanges.length === 0 && pending === null && (
                        <p className="assistant-intro">
                            {translate("assistant_intro")}
                        </p>
                    )}
                    {exchanges.map((exchange, idx) => {
                        const note = endNote(exchange.end);
                        return (
                            <div key={idx}>
                                <div className="assistant-question">
                                    {exchange.question}
                                </div>
                                {exchange.answer !== "" && (
                                    <div className="assistant-answer">
                                        <Answer text={exchange.answer} />
                                    </div>
                                )}
                                {note && (
                                    <div className="assistant-note">{note}</div>
                                )}
                            </div>
                        );
                    })}
                    {pending !== null && (
                        <div>
                            <div className="assistant-question">{pending}</div>
                            <div className="assistant-answer">
                                {streamed === "" ? (
                                    <CircularProgress size={18} />
                                ) : (
                                    <Answer text={streamed} />
                                )}
                            </div>
                        </div>
                    )}
                    <div ref={bottomRef} />
                </div>

                <div className="assistant-input">
                    <TextField
                        fullWidth
                        multiline
                        maxRows={6}
                        size="small"
                        placeholder={translate("assistant_placeholder")}
                        value={question}
                        onChange={(e) => setQuestion(e.target.value)}
                        onKeyDown={onKeyDown}
                    />
                    {pending === null ? (
                        <IconButton
                            color="primary"
                            onClick={ask}
                            disabled={question.trim() === ""}
                            aria-label={translate("assistant_send")}
                        >
                            <SendIcon />
                        </IconButton>
                    ) : (
                        <IconButton
                            onClick={stop}
                            aria-label={translate("assistant_stop")}
                        >
                            <StopIcon />
                        </IconButton>
                    )}
                </div>
            </div>
        </Drawer>
    );
}
