import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BackendClient } from "@/utils/backend/client";
import {
    AiProviderInfo,
    AssistantExchange,
    AssistantReplyEnd,
} from "@/utils/backend/models";
import { JSX, useContext, useEffect, useState } from "react";
import { MarkdownText } from "../../Markdown/MarkdownText";

import "@/styles/Assistant/ConversationPrintView.css";

/** The conversation with the assistant, as chat bubbles, printed to PDF once rendered. */
export default function ConversationPrintView(): JSX.Element {
    const { appReady } = useContext(AppContext);
    const { translate, formatTimeDate, settings } =
        useContext(I18nSettingsContext);
    const [exchanges, setExchanges] = useState<AssistantExchange[]>();
    const [providers, setProviders] = useState<AiProviderInfo[]>();
    // When it is exported, as it is printed
    const [now] = useState(() => Math.floor(Date.now() / 1000));

    useEffect(() => {
        if (!appReady) return;
        BackendClient.getAssistantExport().then(setExchanges);
        BackendClient.getAiProviders().then(setProviders);
    }, [appReady]);

    useEffect(() => {
        if (!exchanges || !providers) return;
        (async () => {
            // The window is never shown: only the fonts must be loaded before printing
            await document.fonts.ready;
            await BackendClient.assistantExportReady();
        })();
    }, [exchanges, providers]);

    if (!exchanges || !providers) {
        return <></>;
    }

    const provider = providers.find((p) => p.id === settings.aiProvider);
    const model = settings.aiModel || provider?.models[0];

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
        <div className="conversation-print">
            <header className="conversation-print-header">
                <h1>{translate("assistant_conversation")}</h1>
                <span>
                    {[
                        formatTimeDate(now),
                        provider &&
                            (model
                                ? `${provider.name} · ${model}`
                                : provider.name),
                    ]
                        .filter(Boolean)
                        .join(" — ")}
                </span>
            </header>
            {exchanges.map((exchange, idx) => {
                const note = endNote(exchange.end);
                return (
                    <div key={idx} className="conversation-print-exchange">
                        <div className="conversation-print-question">
                            {exchange.subject && (
                                <div className="conversation-print-subject">
                                    {exchange.subject}
                                </div>
                            )}
                            {exchange.question}
                        </div>
                        {exchange.answer !== "" && (
                            <MarkdownText
                                className="conversation-print-answer"
                                text={exchange.answer}
                            />
                        )}
                        {note && (
                            <div className="conversation-print-note">
                                {note}
                            </div>
                        )}
                    </div>
                );
            })}
        </div>
    );
}
