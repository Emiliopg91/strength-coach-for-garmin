import ReactDOM from "react-dom/client";

import "@/styles/Report/Report.css";
import { I18nSettingsProvider } from "./context/I18nSettingsProvider";
import { AppProvider } from "./context/AppProvider";
import ConversationPrintView from "./components/Assistant/views/ConversationPrintView";

// The conversation comes from the backend, which the panel of the assistant gave it to
ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <I18nSettingsProvider>
        <AppProvider notifyBackend={false}>
            <>
                <ConversationPrintView />
            </>
        </AppProvider>
    </I18nSettingsProvider>,
);
