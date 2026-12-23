import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { BackendClient } from "@/utils/backend/client";
import { BackendListener } from "@/utils/backend/listener";
import { PromptKind, PromptRequest } from "@/utils/backend/models";
import {
    Alert,
    Button,
    Dialog,
    DialogActions,
    DialogContent,
    DialogTitle,
    TextField,
    Typography,
} from "@mui/material";
import { FormEvent, useContext, useState } from "react";
import { closeUnlessBackdrop } from "@/utils/DialogUtils";
import "@/styles/Dialogs/Dialogs.css";
import { MarkdownText } from "../Markdown/MarkdownText";

type Field = { key: string; type: "text" | "email" | "password" };

const FIELDS: Record<PromptKind, Field[]> = {
    [PromptKind.ConnectCredentials]: [
        { key: "email", type: "email" },
        { key: "password", type: "password" },
    ],
    [PromptKind.ConnectMfa]: [{ key: "prompt_connect_mfa", type: "text" }],
    [PromptKind.SudoPassword]: [{ key: "password", type: "password" }],
    [PromptKind.Confirm]: [],
};

const TITLES: Record<PromptKind, string> = {
    [PromptKind.ConnectCredentials]: "prompt_connect_credentials",
    [PromptKind.ConnectMfa]: "prompt_connect_mfa",
    [PromptKind.SudoPassword]: "prompt_sudo_password",
    [PromptKind.Confirm]: "prompt_confirm",
};

/** Answer of a confirmation that approves every change of the assistant's current question. */
const CONFIRM_ALL = "all";
/** Answer of a confirmation that declines every change of the assistant's current question. */
const DECLINE_ALL = "none";

// Shows, one at a time, the inputs the backend asks for and sends back the answers
export function PromptDialog() {
    const [queue, setQueue] = useState<PromptRequest[]>([]);

    useBackendEvent(BackendListener.onPromptRequested, (request) => {
        setQueue((previous) => [...previous, request]);
    });

    const current = queue.at(0);
    if (!current) {
        return null;
    }

    const send = (id: number, values: string[] | null) => {
        BackendClient.answerPrompt(id, values).catch((err) =>
            console.error("Could not answer prompt " + id, err),
        );
    };

    const answer = (values: string[] | null) => {
        setQueue((previous) => previous.filter((r) => r.id !== current.id));
        send(current.id, values);
    };

    const sameConversation = (r: PromptRequest) =>
        r.kind == PromptKind.Confirm && r.conversation == current.conversation;

    // The backend approves, or declines, the changes still to come; those already waiting are
    // answered the same here, but for those of other conversations
    const answerAll = (approve: boolean) => {
        const waiting = queue.filter(sameConversation);
        setQueue((previous) => previous.filter((r) => !sameConversation(r)));
        send(current.id, [approve ? CONFIRM_ALL : DECLINE_ALL]);
        waiting
            .filter((r) => r.id !== current.id)
            .forEach((r) => send(r.id, approve ? [] : null));
    };

    // Keyed so every request starts with its own fresh fields
    return (
        <PromptForm
            key={current.id}
            request={current}
            onAnswer={answer}
            onAnswerAll={answerAll}
        />
    );
}

type FormProps = {
    request: PromptRequest;
    onAnswer: (values: string[] | null) => void;
    /** Approves, or declines, this confirmation and every other one of the same question. */
    onAnswerAll: (approve: boolean) => void;
};

function PromptForm({ request, onAnswer, onAnswerAll }: FormProps) {
    const confirm = request.kind == PromptKind.Confirm;
    // Escape too: a change to confirm is declined with the rest of the question
    const cancel = () => (confirm ? onAnswerAll(false) : onAnswer(null));
    const { translate } = useContext(I18nSettingsContext);
    const fields = FIELDS[request.kind];

    const [values, setValues] = useState<string[]>(() =>
        fields.map((_, i) => (i == 0 ? (request.prefill ?? "") : "")),
    );

    const complete = values.every((v) => v.length > 0);

    const submit = (e: FormEvent) => {
        e.preventDefault();
        if (complete) {
            onAnswer(values);
        }
    };

    const message = (() => {
        switch (request.kind) {
            case PromptKind.ConnectMfa:
                return translate("prompt_connect_mfa_msg", [
                    request.detail ?? "",
                ]);
            case PromptKind.SudoPassword:
                return translate("prompt_sudo_password_msg");
            case PromptKind.Confirm:
                return translate("prompt_confirm_msg");
            default:
                return null;
        }
    })();

    const error = (() => {
        if (!request.detail) {
            return null;
        }
        switch (request.kind) {
            case PromptKind.ConnectCredentials:
                return translate("prompt_connect_login_failed", [
                    request.detail,
                ]);
            case PromptKind.SudoPassword:
                return translate("prompt_sudo_wrong_password");
            default:
                return null;
        }
    })();

    // The first empty field gets the focus, so a prefilled email jumps straight to the password
    const focused = Math.max(
        0,
        values.findIndex((v) => v.length == 0),
    );

    return (
        <Dialog
            open={true}
            onClose={closeUnlessBackdrop(cancel)}
            // The changes to confirm, with their table of values, size it to fit them
            className={
                request.kind == PromptKind.Confirm
                    ? "prompt-dialog prompt-dialog-fit"
                    : "prompt-dialog"
            }
            fullWidth={request.kind != PromptKind.Confirm}
            maxWidth={request.kind == PromptKind.Confirm ? false : "xs"}
        >
            <form onSubmit={submit}>
                <DialogTitle>{translate(TITLES[request.kind])}</DialogTitle>
                <DialogContent dividers>
                    <div className="dialog-fields">
                        {message && <Typography>{message}</Typography>}
                        {/* The change, in Markdown: what is done and a table of the values */}
                        {request.kind == PromptKind.Confirm &&
                            request.detail && (
                                <MarkdownText
                                    className="prompt-confirm-detail"
                                    text={request.detail}
                                />
                            )}
                        {error && <Alert severity="error">{error}</Alert>}
                        {fields.map((field, i) => (
                            <TextField
                                key={field.key}
                                label={translate(field.key)}
                                type={field.type}
                                value={values[i]}
                                autoFocus={i == focused}
                                autoComplete="off"
                                size="small"
                                fullWidth
                                onChange={(e) =>
                                    setValues((previous) =>
                                        previous.map((v, j) =>
                                            j == i ? e.target.value : v,
                                        ),
                                    )
                                }
                            />
                        ))}
                    </div>
                </DialogContent>
                <DialogActions>
                    {/* A change can be declined alone; cancel stops all of the question */}
                    <Button
                        onClick={cancel}
                        title={
                            confirm ? translate("cancel_all_hint") : undefined
                        }
                    >
                        {translate("cancel")}
                    </Button>
                    {confirm && (
                        <Button
                            onClick={() => onAnswer(null)}
                            title={translate("reject_hint")}
                        >
                            {translate("reject")}
                        </Button>
                    )}
                    {confirm && (
                        <Button
                            onClick={() => onAnswerAll(true)}
                            title={translate("accept_all_hint")}
                        >
                            {translate("accept_all")}
                        </Button>
                    )}
                    <Button
                        type="submit"
                        variant="contained"
                        disabled={!complete}
                    >
                        {translate("accept")}
                    </Button>
                </DialogActions>
            </form>
        </Dialog>
    );
}
