import { AssistantSubject } from "./AssistantUtils";
import { AssistantReplyEnd } from "./backend/models";

/** Something the assistant wrote. */
export type AssistantText = {
    text: string;
    /** When it was written, in seconds. */
    time: number;
};

/** A question to the assistant. */
export type Question = {
    question: string;
    subject: AssistantSubject | null;
    /** When it was asked, in seconds. */
    askedAt: number;
};

/** A question to the assistant with its reply. */
export type Exchange = Question & {
    /** What the assistant wrote before each thing it did, apart from the reply. */
    preambles: AssistantText[];
    answer: string;
    /** When the reply ended, in seconds. */
    answeredAt: number;
    end: AssistantReplyEnd;
};

/** A conversation with the assistant, in a tab of its panel. */
export type Conversation = {
    /** Its id in the backend, never used again once closed. */
    id: number;
    /** The one the model suggested from its first question, `null` until it arrives. */
    title: string | null;
    exchanges: Exchange[];
    /** Activity, exercise or workout attached to the next question. */
    subject: AssistantSubject | null;
    /** Question being answered, if any. */
    pending: Question | null;
};

/** The open conversations, always one at least, and the one shown. */
export type Conversations = {
    list: Conversation[];
    activeId: number;
    nextId: number;
};

function emptyConversation(id: number): Conversation {
    return { id, title: null, exchanges: [], subject: null, pending: null };
}

/** A single conversation, just started. */
export function initialConversations(): Conversations {
    return { list: [emptyConversation(1)], activeId: 1, nextId: 2 };
}

/** Starts a conversation after the others and shows it. */
export function openConversation(state: Conversations): Conversations {
    return {
        list: [...state.list, emptyConversation(state.nextId)],
        activeId: state.nextId,
        nextId: state.nextId + 1,
    };
}

/**
 * Closes a conversation. If it was the one shown, the next one is, or the previous one if it was
 * the last; closing the only one starts another.
 */
export function closeConversation(
    state: Conversations,
    id: number,
): Conversations {
    const index = state.list.findIndex((c) => c.id === id);
    if (index < 0) return state;
    const list = state.list.filter((c) => c.id !== id);
    if (list.length === 0) return openConversation({ ...state, list });
    const activeId =
        state.activeId === id
            ? list[Math.min(index, list.length - 1)].id
            : state.activeId;
    return { ...state, list, activeId };
}

/** Changes a conversation, if it's still open. */
export function updateConversation(
    state: Conversations,
    id: number,
    change: (conversation: Conversation) => Partial<Conversation>,
): Conversations {
    return {
        ...state,
        list: state.list.map((c) => (c.id === id ? { ...c, ...change(c) } : c)),
    };
}

/**
 * Shows a new conversation with `subject` attached to its first question. The one shown is used if
 * nothing was asked in it yet, instead of leaving it empty.
 */
export function openConversationAbout(
    state: Conversations,
    subject: AssistantSubject,
): Conversations {
    const active = state.list.find((c) => c.id === state.activeId);
    const unused =
        active && active.exchanges.length === 0 && active.pending === null;
    const opened = unused ? state : openConversation(state);
    return updateConversation(opened, opened.activeId, () => ({ subject }));
}

/** The question a conversation starts with, `null` until there is one. */
function firstQuestion(conversation: Conversation): string | null {
    return (
        conversation.exchanges.at(0)?.question ??
        conversation.pending?.question ??
        null
    );
}

/**
 * Sets the title suggested for the conversation that starts with `question`, unless it no longer
 * does, as when that question was stopped.
 */
export function suggestTitle(
    state: Conversations,
    id: number,
    question: string,
    title: string,
): Conversations {
    return updateConversation(state, id, (c) =>
        firstQuestion(c) === question ? { title } : {},
    );
}

/**
 * What names a conversation: its title, or its first question until it arrives. `null` until there
 * is a question.
 */
export function conversationTitle(conversation: Conversation): string | null {
    const question = firstQuestion(conversation);
    return question === null ? null : (conversation.title ?? question);
}
