import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { nextThinkingVerb } from "@/utils/AssistantUtils";
import { JSX, useContext, useEffect, useState } from "react";

const CHANGE_EVERY_MS = 4000;

/** What the assistant does while it tells nothing: a verb that changes from time to time. */
export function ThinkingVerb(): JSX.Element {
    const { translate } = useContext(I18nSettingsContext);
    const verbs = translate("assistant_thinking_verbs");
    const [verb, setVerb] = useState(() => nextThinkingVerb(verbs));

    useEffect(() => {
        const timer = setInterval(
            () => setVerb((current) => nextThinkingVerb(verbs, current)),
            CHANGE_EVERY_MS,
        );
        return () => clearInterval(timer);
    }, [verbs]);

    return <>{verb}</>;
}
