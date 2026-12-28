import { describe, expect, it } from "vitest";
import {
    assistantQuestion,
    exerciseSubjectId,
    nextThinkingVerb,
    subjectPrompt,
    suggestedQuestions,
} from "@/utils/AssistantUtils";

describe("subjectPrompt", () => {
    it("names the id and the tool that reads each kind", () => {
        expect(
            subjectPrompt({
                kind: "activity",
                id: "1734000000",
                label: "Pecho · 12/12/2026",
            }),
        ).toBe(
            'About the activity with id 1734000000 ("Pecho · 12/12/2026"): read it with get_activity.',
        );
        expect(
            subjectPrompt({
                kind: "exercise",
                id: exerciseSubjectId(4, 21),
                label: "Press",
            }),
        ).toContain('id 4:21 ("Press"): read it with get_exercise_history');
        expect(
            subjectPrompt({ kind: "workout", id: "7", label: "Pierna" }),
        ).toContain("read it with get_workout");
        expect(
            subjectPrompt({
                kind: "nutrition",
                id: "2026-12-28",
                label: "Nutrición · 28/12/2026",
            }),
        ).toContain("id 2026-12-28 (");
    });

    it("escapes quotes in the label", () => {
        expect(
            subjectPrompt({ kind: "workout", id: "7", label: 'Día "A"' }),
        ).toContain('("Día \\"A\\"")');
    });
});

describe("suggestedQuestions", () => {
    it("depends on the kind of the subject", () => {
        expect(suggestedQuestions(null)).toContain("assistant_suggestion_week");
        const subject = { kind: "workout", id: "7", label: "Pierna" } as const;
        expect(suggestedQuestions(subject)).toContain(
            "assistant_suggestion_workout_review",
        );
    });
});

describe("assistantQuestion", () => {
    it("sends the question alone without a subject", () => {
        expect(assistantQuestion("¿Qué tal?", null)).toBe("¿Qué tal?");
    });

    it("puts the subject before the question", () => {
        const subject = { kind: "workout", id: "7", label: "Pierna" } as const;
        expect(assistantQuestion("¿Qué tal?", subject)).toBe(
            `${subjectPrompt(subject)}\n\n¿Qué tal?`,
        );
    });
});

describe("nextThinkingVerb", () => {
    it("never repeats the verb shown", () => {
        for (let i = 0; i < 20; i++) {
            expect(nextThinkingVerb("Thinking, Bracing", "Thinking")).toBe(
                "Bracing",
            );
        }
    });

    it("keeps the only verb there is", () => {
        expect(nextThinkingVerb("Thinking", "Thinking")).toBe("Thinking");
    });
});
