import { AssistantSubject } from "@/utils/AssistantUtils";
import { createContext } from "react";

export type AssistantContextType = {
    /** Whether the assistant is set up and can be asked. */
    available: boolean;
    /** Opens a new conversation with an activity, exercise, workout or the nutrition of a day attached to its first question. */
    askAbout: (subject: AssistantSubject) => void;
};

export const AssistantContext = createContext<AssistantContextType>({
    available: false,
    askAbout: () => {
        /* empty */
    },
});
