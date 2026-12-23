import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BackendClient } from "@/utils/backend/client";
import {
    AiProviderInfo,
    AssistantReplyEnd,
    AssistantStreamEvent,
} from "@/utils/backend/models";
import {
    Chip,
    CircularProgress,
    Drawer,
    Fab,
    IconButton,
    TextField,
    Tooltip,
} from "@mui/material";
import AddCommentIcon from "@mui/icons-material/AddComment";
import CloseIcon from "@mui/icons-material/Close";
import SettingsIcon from "@mui/icons-material/Settings";
import SendIcon from "@mui/icons-material/Send";
import StopIcon from "@mui/icons-material/Stop";
import DirectionsRunIcon from "@mui/icons-material/DirectionsRun";
import FitnessCenterIcon from "@mui/icons-material/FitnessCenter";
import ListAltIcon from "@mui/icons-material/ListAlt";
import KeyboardArrowDownIcon from "@mui/icons-material/KeyboardArrowDown";
import PictureAsPdfIcon from "@mui/icons-material/PictureAsPdf";
import {
    AssistantSubject,
    AssistantSubjectKind,
    assistantQuestion,
} from "@/utils/AssistantUtils";
import {
    JSX,
    KeyboardEvent,
    PointerEvent,
    useContext,
    useEffect,
    useRef,
    useState,
} from "react";
import { MarkdownText } from "../Markdown/MarkdownText";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { AssistantSettings } from "./modals/AssistantSettings";
import "@/styles/Assistant/Assistant.css";

type Props = {
    open: boolean;
    onClose: () => void;
    /** Activity, exercise or workout attached to the next question. */
    subject: AssistantSubject | null;
    onSubjectChange: (subject: AssistantSubject | null) => void;
    /** Providers the assistant can use. */
    providers: AiProviderInfo[];
    onProvidersChange: (providers: AiProviderInfo[]) => void;
};

type Exchange = {
    question: string;
    subject: AssistantSubject | null;
    /** What the assistant wrote before each thing it did, apart from the reply. */
    preambles: string[];
    answer: string;
    end: AssistantReplyEnd;
};

/** Narrowest the panel gets, as it opens, as a share of the window. */
const MIN_WIDTH_RATIO = 0.5;
/** Widest the panel gets, as a share of the window. */
const MAX_WIDTH_RATIO = 0.9;

const subjectIcons: Record<AssistantSubjectKind, JSX.Element> = {
    activity: <DirectionsRunIcon />,
    exercise: <FitnessCenterIcon />,
    workout: <ListAltIcon />,
};

/** A question of the user, with what it is about. */
function Question({
    text,
    subject,
}: {
    text: string;
    subject: AssistantSubject | null;
}) {
    return (
        <div className="assistant-question">
            {subject && (
                <Chip
                    size="small"
                    className="assistant-question-subject"
                    icon={subjectIcons[subject.kind]}
                    label={subject.label}
                />
            )}
            {text}
        </div>
    );
}

/**
 * Side panel to talk with the AI assistant. It stays mounted while closed, so the conversation is
 * kept until a new one starts or the app closes, as in the backend.
 */
export function Assistant({
    open,
    onClose,
    subject,
    onSubjectChange,
    providers,
    onProvidersChange,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const loadingTask = useLoadingTask();
    const [settingsOpened, setSettingsOpened] = useState(false);
    const [exchanges, setExchanges] = useState<Exchange[]>([]);
    const [question, setQuestion] = useState("");
    // Question being answered with its subject, and the reply as it arrives
    const [pending, setPending] = useState<{
        question: string;
        subject: AssistantSubject | null;
    } | null>(null);
    const [streamed, setStreamed] = useState("");
    // What it wrote before each thing it did, kept in bubbles of their own
    const [preambles, setPreambles] = useState<string[]>([]);
    // What the assistant is doing, such as the data it reads, until it writes again
    const [activity, setActivity] = useState<string | null>(null);
    // Width of the panel, widened by dragging its left edge
    // in pixels; `null` until dragged, the narrowest, which follows the window
    const [width, setWidth] = useState<number | null>(null);
    const messagesRef = useRef<HTMLDivElement>(null);
    // Whether the conversation is scrolled up from its end, which shows a button to go down
    const [scrolledUp, setScrolledUp] = useState(false);
    const inputRef = useRef<HTMLTextAreaElement>(null);

    const providerInfo = providers.find((p) => p.active);
    // Why questions can't be asked, if they can't
    const unavailable = !providerInfo
        ? translate("assistant_off")
        : !providerInfo.ready
          ? translate("ai_claude_code_missing")
          : null;
    // Down to the end as the conversation grows: the question asked, and its reply as it arrives
    // To its very end, padding included, where the button to go down hides
    useEffect(() => {
        const messages = messagesRef.current;
        messages?.scrollTo({ top: messages.scrollHeight });
    }, [exchanges, streamed, activity, pending]);

    // A few pixels of margin, as the scroll may stop short of the exact end
    const checkScrolledUp = () => {
        const messages = messagesRef.current;
        if (!messages) return;
        setScrolledUp(
            messages.scrollHeight - messages.scrollTop - messages.clientHeight >
                8,
        );
    };

    // After the scroll above
    useEffect(checkScrolledUp, [exchanges, streamed, activity, pending]);

    const scrollToEnd = () => {
        const messages = messagesRef.current;
        messages?.scrollTo({ top: messages.scrollHeight, behavior: "smooth" });
    };

    const ask = () => {
        const asked = question.trim();
        if (asked === "" || pending !== null || unavailable) return;
        const about = subject;
        // Gives the question and its subject back to the field
        const restore = () => {
            setQuestion(asked);
            onSubjectChange(about);
        };
        setQuestion("");
        onSubjectChange(null);
        setPending({ question: asked, subject: about });
        setStreamed("");
        setPreambles([]);
        // What arrives while the question is answered. The text written before an activity only
        // led to it: it stays in a bubble of its own, apart from the reply, with the activity after
        let text = "";
        const written: string[] = [];
        const onEvent = (event: AssistantStreamEvent) => {
            switch (event.kind) {
                case "delta":
                    text += event.text;
                    setStreamed(text);
                    setActivity(null);
                    break;
                case "activity":
                    if (text.trim() !== "") {
                        written.push(text);
                        setPreambles([...written]);
                    }
                    text = "";
                    setStreamed("");
                    // The dots are added when shown
                    setActivity(event.text.replace(/[.…\s]+$/u, ""));
                    break;
            }
        };
        BackendClient.askAssistant(assistantQuestion(asked, about), onEvent)
            .then((reply) => {
                // A stopped question is forgotten: it goes back to the field
                if (reply.end === AssistantReplyEnd.Cancelled) {
                    restore();
                } else {
                    setExchanges((current) => [
                        ...current,
                        {
                            question: asked,
                            subject: about,
                            preambles: written,
                            answer: reply.text,
                            end: reply.end,
                        },
                    ]);
                }
            })
            // The backend already notified the error; the question is kept to retry it
            .catch(restore)
            .finally(() => {
                setPending(null);
                setStreamed("");
                setPreambles([]);
                setActivity(null);
            });
    };

    const stop = () => {
        void BackendClient.cancelAssistant();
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

    const newConversation = () => {
        // Ready to type the first question
        inputRef.current?.focus();
        void BackendClient.resetAssistant().then(() => setExchanges([]));
    };

    const exportConversation = () => {
        loadingTask(
            BackendClient.exportAssistantConversation(
                exchanges.map((exchange) => ({
                    question: exchange.question,
                    subject: exchange.subject?.label ?? null,
                    answer: exchange.answer,
                    end: exchange.end,
                })),
            ),
        );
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
        <Drawer
            anchor="right"
            open={open}
            // Escape stops the question being answered, if any, instead of closing the panel
            onClose={(_, reason) => {
                if (reason === "escapeKeyDown" && pending !== null) {
                    stop();
                } else {
                    onClose();
                }
            }}
            keepMounted
            // Ready to type as soon as it is open, once the focus trap of the drawer has settled
            slotProps={{
                transition: { onEntered: () => inputRef.current?.focus() },
            }}
        >
            <div
                className="assistant"
                // The limits also hold when the window is resized afterwards
                style={{
                    width: width ?? `${MIN_WIDTH_RATIO * 100}vw`,
                    minWidth: `${MIN_WIDTH_RATIO * 100}vw`,
                    maxWidth: `${MAX_WIDTH_RATIO * 100}vw`,
                }}
            >
                <div
                    className="assistant-resize"
                    onPointerDown={startResize}
                    aria-hidden
                />
                <div className="assistant-header">
                    <span className="assistant-title">
                        {translate("assistant")}
                    </span>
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
                                    pending !== null || exchanges.length === 0
                                }
                                aria-label={translate("assistant_export")}
                            >
                                <PictureAsPdfIcon />
                            </IconButton>
                        </span>
                    </Tooltip>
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

                <div className="assistant-conversation">
                    <div
                        className="assistant-messages"
                        ref={messagesRef}
                        onScroll={checkScrolledUp}
                    >
                        {exchanges.length === 0 && pending === null && (
                            <p className="assistant-intro">
                                {unavailable ?? translate("assistant_intro")}
                            </p>
                        )}
                        {exchanges.map((exchange, idx) => {
                            const note = endNote(exchange.end);
                            return (
                                <div key={idx}>
                                    <Question
                                        text={exchange.question}
                                        subject={exchange.subject}
                                    />
                                    {exchange.preambles.map((preamble, i) => (
                                        <MarkdownText
                                            key={i}
                                            className="assistant-answer"
                                            text={preamble}
                                        />
                                    ))}
                                    {exchange.answer !== "" && (
                                        <MarkdownText
                                            className="assistant-answer"
                                            text={exchange.answer}
                                        />
                                    )}
                                    {note && (
                                        <div className="assistant-note">
                                            {note}
                                        </div>
                                    )}
                                </div>
                            );
                        })}
                        {pending !== null && (
                            <div>
                                <Question
                                    text={pending.question}
                                    subject={pending.subject}
                                />
                                {preambles.map((preamble, i) => (
                                    <MarkdownText
                                        key={i}
                                        className="assistant-answer"
                                        text={preamble}
                                    />
                                ))}
                                <div className="assistant-answer">
                                    {activity === null && streamed !== "" ? (
                                        <MarkdownText text={streamed} />
                                    ) : (
                                        <div className="assistant-activity">
                                            <CircularProgress size={18} />
                                            <span>
                                                {activity ??
                                                    translate(
                                                        "assistant_thinking",
                                                    )}
                                                …
                                            </span>
                                        </div>
                                    )}
                                </div>
                            </div>
                        )}
                    </div>
                    {scrolledUp && (
                        <Tooltip title={translate("assistant_scroll_end")}>
                            <Fab
                                size="small"
                                className="assistant-scroll-end"
                                aria-label={translate("assistant_scroll_end")}
                                onClick={scrollToEnd}
                            >
                                <KeyboardArrowDownIcon />
                            </Fab>
                        </Tooltip>
                    )}
                </div>

                {subject && (
                    <div className="assistant-subject">
                        <Chip
                            size="small"
                            icon={subjectIcons[subject.kind]}
                            label={subject.label}
                            onDelete={() => onSubjectChange(null)}
                        />
                    </div>
                )}
                <div className="assistant-input">
                    <TextField
                        inputRef={inputRef}
                        fullWidth
                        multiline
                        maxRows={6}
                        size="small"
                        placeholder={translate("assistant_placeholder")}
                        disabled={unavailable !== null}
                        value={question}
                        onChange={(e) => setQuestion(e.target.value)}
                        onKeyDown={onKeyDown}
                    />
                    {pending === null ? (
                        <IconButton
                            color="primary"
                            onClick={ask}
                            disabled={
                                question.trim() === "" || unavailable !== null
                            }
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
            {settingsOpened && (
                <AssistantSettings
                    providers={providers}
                    onProvidersChange={onProvidersChange}
                    onClose={() => setSettingsOpened(false)}
                />
            )}
        </Drawer>
    );
}
