import { describe, expect, it } from "vitest";
import {
    closeConversation,
    conversationTitle,
    initialConversations,
    openConversation,
    openConversationAbout,
    suggestTitle,
    updateConversation,
} from "@/utils/AssistantConversations";
import { AssistantReplyEnd } from "@/utils/backend/models";

// Conversations 1, 2 and 3, with the last one shown
const three = () => openConversation(openConversation(initialConversations()));
const ids = (state: ReturnType<typeof three>) => state.list.map((c) => c.id);

describe("openConversation", () => {
    it("adds a conversation at the end and shows it", () => {
        const state = three();
        expect(ids(state)).toEqual([1, 2, 3]);
        expect(state.activeId).toBe(3);
    });
});

describe("openConversationAbout", () => {
    const subject = { kind: "workout", id: "7", label: "Pierna" } as const;
    const pending = { question: "¿Qué tal?", subject: null, askedAt: 1 };

    it("starts another conversation when the one shown has questions", () => {
        const asked = updateConversation(initialConversations(), 1, () => ({
            pending,
        }));
        const state = openConversationAbout(asked, subject);
        expect(state.activeId).toBe(2);
        expect(state.list.map((c) => c.subject)).toEqual([null, subject]);
    });

    it("uses the one shown when nothing was asked in it", () => {
        const state = openConversationAbout(initialConversations(), subject);
        expect(ids(state)).toEqual([1]);
        expect(state.list[0].subject).toEqual(subject);
    });
});

describe("closeConversation", () => {
    it("shows the next one, or the previous one after the last", () => {
        const middle = closeConversation({ ...three(), activeId: 2 }, 2);
        expect(ids(middle)).toEqual([1, 3]);
        expect(middle.activeId).toBe(3);
        expect(closeConversation(middle, 3).activeId).toBe(1);
    });

    it("keeps the one shown when another is closed", () => {
        expect(closeConversation(three(), 1).activeId).toBe(3);
    });

    it("starts another one, with a new id, when the only one is closed", () => {
        const state = closeConversation(initialConversations(), 1);
        expect(ids(state)).toEqual([2]);
        expect(state.activeId).toBe(2);
    });

    it("ignores one already closed", () => {
        const state = three();
        expect(closeConversation(state, 9)).toBe(state);
    });
});

describe("updateConversation", () => {
    it("changes only that conversation", () => {
        const pending = { question: "¿Qué tal?", subject: null, askedAt: 1 };
        const state = updateConversation(three(), 2, () => ({ pending }));
        expect(state.list.map((c) => c.pending)).toEqual([null, pending, null]);
    });
});

describe("conversationTitle", () => {
    it("is the first question until a title is suggested", () => {
        const [conversation] = initialConversations().list;
        expect(conversationTitle(conversation)).toBeNull();
        const pending = { question: "Second", subject: null, askedAt: 1 };
        expect(conversationTitle({ ...conversation, pending })).toBe("Second");
        const exchange = {
            question: "First",
            subject: null,
            askedAt: 1,
            preambles: [],
            answer: "",
            answeredAt: 2,
            end: AssistantReplyEnd.Complete,
        };
        expect(
            conversationTitle({
                ...conversation,
                exchanges: [exchange],
                pending,
            }),
        ).toBe("First");
    });
});

describe("suggestTitle", () => {
    const asking = (question: string) =>
        updateConversation(initialConversations(), 1, () => ({
            pending: { question, subject: null, askedAt: 1 },
        }));

    it("names the conversation that starts with the question", () => {
        const state = suggestTitle(asking("¿Qué tal?"), 1, "¿Qué tal?", "Hoy");
        expect(conversationTitle(state.list[0])).toBe("Hoy");
    });

    it("ignores the title of a question stopped", () => {
        const stopped = suggestTitle(initialConversations(), 1, "A", "Title A");
        expect(conversationTitle(stopped.list[0])).toBeNull();
        const another = suggestTitle(asking("B"), 1, "A", "Title A");
        expect(conversationTitle(another.list[0])).toBe("B");
    });
});
