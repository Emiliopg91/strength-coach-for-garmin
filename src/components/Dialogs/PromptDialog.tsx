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
    [PromptKind.ConfirmWeb]: [],
};

const TITLES: Record<PromptKind, string> = {
    [PromptKind.ConnectCredentials]: "prompt_connect_credentials",
    [PromptKind.ConnectMfa]: "prompt_connect_mfa",
    [PromptKind.SudoPassword]: "prompt_sudo_password",
    [PromptKind.Confirm]: "prompt_confirm",
    [PromptKind.ConfirmWeb]: "prompt_confirm_web",
};

/** Whether a prompt asks to approve something of the assistant: a change or going out to the web. */
const isApproval = (kind: PromptKind) =>
    kind == PromptKind.Confirm || kind == PromptKind.ConfirmWeb;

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

    // The backend approves, or declines, the changes still to come; those already waiting are
    // answered the same here, but for those of other conversations. Going out to the web is
    // declined with them, but not approved
    const answerAll = (approve: boolean) => {
        const reached = (r: PromptRequest) =>
            r.conversation == current.conversation &&
            (approve ? r.kind == PromptKind.Confirm : isApproval(r.kind));
        const waiting = queue.filter(reached);
        setQueue((previous) => previous.filter((r) => !reached(r)));
        send(current.id, [approve ? CONFIRM_ALL : DECLINE_ALL]);
        waiting
            .filter((r) => r.id !== current.id)
            .forEach((r) => send(r.id, approve ? [] : null));
    };

    // Those waiting count too, whatever the assistant said of this one
    const several =
        current.kind == PromptKind.Confirm &&
        (current.moreChanges ||
            queue.some(
                (r) =>
                    r.id !== current.id &&
                    r.kind == PromptKind.Confirm &&
                    r.conversation == current.conversation,
            ));

    // Keyed so every request starts with its own fresh fields
    return (
        <PromptForm
            key={current.id}
            request={current}
            several={several}
            onAnswer={answer}
            onAnswerAll={answerAll}
        />
    );
}

type FormProps = {
    request: PromptRequest;
    /** Whether it's one of several changes, which can be answered together. */
    several: boolean;
    onAnswer: (values: string[] | null) => void;
    /** Approves, or declines, this confirmation and every other one of the same question. */
    onAnswerAll: (approve: boolean) => void;
};

function PromptForm({ request, several, onAnswer, onAnswerAll }: FormProps) {
    const confirm = isApproval(request.kind);
    const web = request.kind == PromptKind.ConfirmWeb;
    // Escape too: one of several changes is declined with the rest of them, anything else alone
    const cancel = () => (several ? onAnswerAll(false) : onAnswer(null));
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
                confirm && !web
                    ? "prompt-dialog prompt-dialog-fit"
                    : "prompt-dialog"
            }
            fullWidth={!confirm || web}
            maxWidth={confirm && !web ? false : "xs"}
        >
            <form onSubmit={submit}>
                <DialogTitle>{translate(TITLES[request.kind])}</DialogTitle>
                <DialogContent dividers>
                    <div className="dialog-fields">
                        {message && <Typography>{message}</Typography>}
                        {/* What to approve, in Markdown: for a change, a table of the values too */}
                        {confirm && request.detail && (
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
                    {/* A change can be declined alone; cancel declines them all */}
                    {(!confirm || several) && (
                        <Button
                            onClick={cancel}
                            title={
                                several
                                    ? translate("cancel_all_hint")
                                    : undefined
                            }
                        >
                            {translate("cancel")}
                        </Button>
                    )}
                    {confirm && (
                        <Button
                            onClick={() => onAnswer(null)}
                            title={translate(
                                web ? "reject_web_hint" : "reject_hint",
                            )}
                        >
                            {translate("reject")}
                        </Button>
                    )}
                    {/* Declining on the left, accepting on the right */}
                    <div className="dialog-actions-spacer" />
                    {several && (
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
