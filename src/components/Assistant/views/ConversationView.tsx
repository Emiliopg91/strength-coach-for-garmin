import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import {
    AssistantText,
    Conversation,
    Question,
} from "@/utils/AssistantConversations";
import {
    AssistantSubjectKind,
    assistantQuestion,
    suggestedQuestions,
} from "@/utils/AssistantUtils";
import { BackendClient } from "@/utils/backend/client";
import {
    AssistantReplyEnd,
    AssistantStreamEvent,
} from "@/utils/backend/models";
import {
    Chip,
    CircularProgress,
    Fab,
    IconButton,
    TextField,
    Tooltip,
} from "@mui/material";
import DirectionsRunIcon from "@mui/icons-material/DirectionsRun";
import FitnessCenterIcon from "@mui/icons-material/FitnessCenter";
import KeyboardArrowDownIcon from "@mui/icons-material/KeyboardArrowDown";
import ListAltIcon from "@mui/icons-material/ListAlt";
import RestaurantIcon from "@mui/icons-material/Restaurant";
import SendIcon from "@mui/icons-material/Send";
import StopIcon from "@mui/icons-material/Stop";
import {
    JSX,
    KeyboardEvent,
    useContext,
    useEffect,
    useRef,
    useState,
} from "react";
import { MarkdownText } from "../../Markdown/MarkdownText";
import { ThinkingVerb } from "./ThinkingVerb";

type Props = {
    conversation: Conversation;
    /** Whether its tab is the one shown. */
    active: boolean;
    /** Whether its field takes the focus, ready to type. */
    focused: boolean;
    /** Why questions can't be asked, if they can't. */
    unavailable: string | null;
    /** Changes the conversation, if it's still open. */
    onChange: (
        change: (conversation: Conversation) => Partial<Conversation>,
    ) => void;
    /** A title for the conversation that starts with `question` arrived. */
    onTitle: (question: string, title: string) => void;
    /** Stops the question being answered. */
    onStop: () => void;
};

const subjectIcons: Record<AssistantSubjectKind, JSX.Element> = {
    activity: <DirectionsRunIcon />,
    exercise: <FitnessCenterIcon />,
    workout: <ListAltIcon />,
    nutrition: <RestaurantIcon />,
};

/** When a bubble was written: the time, and the day too on hovering it. */
function BubbleTime({ time }: { time: number }) {
    const { formatTime, formatTimeDate } = useContext(I18nSettingsContext);
    return (
        <div className="assistant-time" title={formatTimeDate(time)}>
            {formatTime(time)}
        </div>
    );
}

/** A question of the user, with what it is about. */
function QuestionBubble({
    question: { question, subject, askedAt },
}: {
    question: Question;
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
            {question}
            <BubbleTime time={askedAt} />
        </div>
    );
}

/** Something the assistant wrote, already complete. */
function AnswerBubble({ text, time }: AssistantText) {
    return (
        <div className="assistant-answer">
            <MarkdownText text={text} />
            <BubbleTime time={time} />
        </div>
    );
}

/** The current time, in seconds. */
function now(): number {
    return Math.floor(Date.now() / 1000);
}

/**
 * A conversation with the assistant. It stays mounted while another tab is shown, so its question
 * goes on being answered and what is typed is kept.
 */
export function ConversationView({
    conversation,
    active,
    focused,
    unavailable,
    onChange,
    onTitle,
    onStop,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const { exchanges, pending, subject } = conversation;
    const [question, setQuestion] = useState("");
    // The reply to the pending question as it arrives
    const [streamed, setStreamed] = useState("");
    // What it wrote before each thing it did, kept in bubbles of their own
    const [preambles, setPreambles] = useState<AssistantText[]>([]);
    // What the assistant is doing, such as the data it reads, until it writes again.
    // Without it nor text of the reply, it is thinking
    const [activity, setActivity] = useState<string | null>(null);
    const messagesRef = useRef<HTMLDivElement>(null);
    // Whether the conversation is scrolled up from its end, which shows a button to go down
    const [scrolledUp, setScrolledUp] = useState(false);
    const inputRef = useRef<HTMLTextAreaElement>(null);

    useEffect(() => {
        if (focused) inputRef.current?.focus();
    }, [focused]);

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

    const ask = (toAsk: string) => {
        const asked = toAsk.trim();
        if (asked === "" || pending !== null || unavailable) return;
        const about = subject;
        const askedAt = now();
        // Gives the question and its subject back to the field
        const restore = () => {
            setQuestion(asked);
            onChange(() => ({ subject: about }));
        };
        setQuestion("");
        onChange(() => ({
            subject: null,
            pending: { question: asked, subject: about, askedAt },
        }));
        // The first question names the conversation, while it is answered
        if (exchanges.length === 0) {
            onChange(() => ({ title: null }));
            void BackendClient.suggestAssistantTitle(
                asked,
                about?.label ?? null,
            ).then((title) => {
                if (title !== null) onTitle(asked, title);
            });
        }
        setStreamed("");
        setPreambles([]);
        // What arrives while the question is answered. The text written before an activity only
        // led to it: it stays in a bubble of its own, apart from the reply, with the activity after
        let text = "";
        const written: AssistantText[] = [];
        const onEvent = (event: AssistantStreamEvent) => {
            switch (event.kind) {
                case "delta":
                    text += event.text;
                    setStreamed(text);
                    setActivity(null);
                    break;
                case "activity":
                case "thinking":
                    if (text.trim() !== "") {
                        written.push({ text, time: now() });
                        setPreambles([...written]);
                    }
                    text = "";
                    setStreamed("");
                    // The dots are added when shown
                    setActivity(
                        event.kind === "activity"
                            ? event.text.replace(/[.…\s]+$/u, "")
                            : null,
                    );
                    break;
            }
        };
        BackendClient.askAssistant(
            conversation.id,
            assistantQuestion(asked, about),
            onEvent,
        )
            .then((reply) => {
                // A stopped question is forgotten: it goes back to the field
                if (reply.end === AssistantReplyEnd.Cancelled) {
                    restore();
                } else {
                    onChange((current) => ({
                        exchanges: [
                            ...current.exchanges,
                            {
                                question: asked,
                                subject: about,
                                askedAt,
                                preambles: written,
                                answer: reply.text,
                                answeredAt: now(),
                                end: reply.end,
                            },
                        ],
                    }));
                }
            })
            // The backend already notified the error; the question is kept to retry it
            .catch(restore)
            .finally(() => {
                onChange(() => ({ pending: null }));
                setStreamed("");
                setPreambles([]);
                setActivity(null);
            });
    };

    const onKeyDown = (e: KeyboardEvent) => {
        if (e.key === "Enter" && !e.shiftKey) {
            e.preventDefault();
            ask(question);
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
        <div
            className={
                active
                    ? "assistant-tab-panel"
                    : "assistant-tab-panel assistant-tab-panel-hidden"
            }
            role="tabpanel"
        >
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
                    {/* Hidden once something is typed, which sending one would discard */}
                    {exchanges.length === 0 &&
                        pending === null &&
                        unavailable === null &&
                        question.trim() === "" && (
                            <div className="assistant-suggestions">
                                {suggestedQuestions(subject).map((key) => (
                                    <Chip
                                        key={key}
                                        variant="outlined"
                                        label={translate(key)}
                                        onClick={() => ask(translate(key))}
                                    />
                                ))}
                            </div>
                        )}
                    {exchanges.map((exchange, idx) => {
                        const note = endNote(exchange.end);
                        return (
                            <div key={idx}>
                                <QuestionBubble question={exchange} />
                                {exchange.preambles.map((preamble, i) => (
                                    <AnswerBubble key={i} {...preamble} />
                                ))}
                                {exchange.answer !== "" && (
                                    <AnswerBubble
                                        text={exchange.answer}
                                        time={exchange.answeredAt}
                                    />
                                )}
                                {note && (
                                    <div className="assistant-note">{note}</div>
                                )}
                            </div>
                        );
                    })}
                    {pending !== null && (
                        <div>
                            <QuestionBubble question={pending} />
                            {preambles.map((preamble, i) => (
                                <AnswerBubble key={i} {...preamble} />
                            ))}
                            <div className="assistant-answer">
                                {activity === null && streamed !== "" ? (
                                    <MarkdownText text={streamed} />
                                ) : (
                                    <div className="assistant-activity">
                                        <CircularProgress size={18} />
                                        <span>
                                            {activity ?? <ThinkingVerb />}…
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
                        onDelete={() => onChange(() => ({ subject: null }))}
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
                        onClick={() => ask(question)}
                        disabled={
                            question.trim() === "" || unavailable !== null
                        }
                        aria-label={translate("assistant_send")}
                    >
                        <SendIcon />
                    </IconButton>
                ) : (
                    <IconButton
                        onClick={onStop}
                        aria-label={translate("assistant_stop")}
                    >
                        <StopIcon />
                    </IconButton>
                )}
            </div>
        </div>
    );
}
