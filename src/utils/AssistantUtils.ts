/** What the assistant can be asked about from the screen that shows it. */
export type AssistantSubjectKind =
    "activity" | "exercise" | "workout" | "nutrition";

/** An activity, exercise, workout or the nutrition of a day attached to the next question to the assistant. */
export type AssistantSubject = {
    kind: AssistantSubjectKind;
    /**
     * Its id as the MCP tools take it: an activity's timestamp, `"cat:id"` for an exercise, the date
     * as `YYYY-MM-DD` for the nutrition of a day.
     */
    id: string;
    /** What the user sees: its name, and the date for an activity or the nutrition. */
    label: string;
};

// The tools of the MCP server that read each kind
const TOOLS: Record<AssistantSubjectKind, string> = {
    activity: "get_activity",
    exercise: "get_exercise_history",
    workout: "get_workout",
    nutrition:
        "get_health, from and to that date, and its meals and goals with get_food_log",
};

// Keys of the questions suggested about each kind, and of the general ones
const SUGGESTIONS: Record<AssistantSubjectKind | "general", string[]> = {
    general: [
        "assistant_suggestion_week",
        "assistant_suggestion_progress",
        "assistant_suggestion_recovery",
    ],
    activity: [
        "assistant_suggestion_activity_review",
        "assistant_suggestion_activity_compare",
        "assistant_suggestion_activity_next",
    ],
    exercise: [
        "assistant_suggestion_exercise_progress",
        "assistant_suggestion_exercise_next",
        "assistant_suggestion_exercise_alternatives",
    ],
    workout: [
        "assistant_suggestion_workout_review",
        "assistant_suggestion_workout_balance",
        "assistant_suggestion_workout_shorten",
    ],
    nutrition: [
        "assistant_suggestion_nutrition_review",
        "assistant_suggestion_nutrition_left",
        "assistant_suggestion_nutrition_training",
    ],
};

/** Translation keys of the questions suggested to start a conversation, about `subject` if any. */
export function suggestedQuestions(subject: AssistantSubject | null): string[] {
    return SUGGESTIONS[subject?.kind ?? "general"];
}

/**
 * One of `verbs`, separated by commas as in the translations, at random but never `current`, so
 * the one shown always changes.
 */
export function nextThinkingVerb(verbs: string, current?: string): string {
    const others = verbs
        .split(",")
        .map((verb) => verb.trim())
        .filter((verb) => verb !== current);
    return others[Math.floor(Math.random() * others.length)] ?? current ?? "";
}

/** Id of an exercise for the assistant's tools. */
export function exerciseSubjectId(category: number, id: number): string {
    return `${category}:${id}`;
}

/**
 * Line put before the question, which tells the model what it is about and how to read it. It is
 * for the model, so it is in English whatever the language of the app.
 */
export function subjectPrompt(subject: AssistantSubject): string {
    return (
        `About the ${subject.kind} with id ${subject.id} ` +
        `(${JSON.stringify(subject.label)}): read it with ${TOOLS[subject.kind]}.`
    );
}

/** What is sent to the assistant: the question, after the subject it is about if any. */
export function assistantQuestion(
    question: string,
    subject: AssistantSubject | null,
): string {
    return subject ? `${subjectPrompt(subject)}\n\n${question}` : question;
}
