import ReactDOM from "react-dom/client";
import App from "@/components/App/App";
import { ThemeProvider } from "@mui/material/styles";
import CssBaseline from "@mui/material/CssBaseline";
import { theme } from "@/theme";

import "@/styles/main.css";
import "@/styles/common.css";
import "@/styles/charts.css";
import { AppProvider } from "./context/AppProvider";
import { I18nSettingsProvider } from "./context/I18nSettingsProvider";
import { LoadingProvider } from "./context/LoadingProvider";
import { DeviceProvider } from "./context/DeviceProvider";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <ThemeProvider theme={theme}>
        <CssBaseline />
        <LoadingProvider>
            <I18nSettingsProvider>
                <AppProvider>
                    <DeviceProvider>
                        <App />
                    </DeviceProvider>
                </AppProvider>
            </I18nSettingsProvider>
        </LoadingProvider>
    </ThemeProvider>,
);
