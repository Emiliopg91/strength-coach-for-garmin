import { createTheme } from "@mui/material/styles";

/** The primary color where it is text, as its own shade is too dark to read. Same as in main.css */
const PRIMARY_TEXT = "#7db8e0";

export const theme = createTheme({
    palette: {
        mode: "dark",
        primary: {
            main: "#1779bd",
        },
        background: {
            default: "#303030",
            paper: "#101010",
        },
    },
    components: {
        MuiButton: {
            styleOverrides: {
                root: {
                    variants: [
                        {
                            props: { variant: "text", color: "primary" },
                            style: { color: PRIMARY_TEXT },
                        },
                        {
                            props: { variant: "outlined", color: "primary" },
                            style: { color: PRIMARY_TEXT },
                        },
                    ],
                },
            },
        },
        MuiFormLabel: {
            styleOverrides: {
                root: {
                    "&.Mui-focused:not(.Mui-error)": { color: PRIMARY_TEXT },
                },
            },
        },
        MuiDialog: {
            styleOverrides: {
                // Anchored to the top of the window instead of vertically centered
                container: { alignItems: "flex-start" },
            },
        },
    },
});
