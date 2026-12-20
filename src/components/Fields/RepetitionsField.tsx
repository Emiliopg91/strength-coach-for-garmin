import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { InputAdornment, TextField } from "@mui/material";
import React, { JSX, useContext, useState } from "react";
import { textWidth } from "./textWidth";
import { ReferenceInput } from "./ReferenceInput";
import "@/styles/Fields/Fields.css";

const parseReps = (text: string) => {
    const reps = Number(text);
    return text != "" && Number.isInteger(reps) && reps >= 0 ? reps : null;
};

type Props = {
    label: string;
    value: number | undefined | null;
    min?: number;
    max?: number | undefined;
    // Read-only target shown after the value ("12/15"); the value may exceed it
    reference?: number | null;
    // Makes the reference editable, shown even while empty
    onReferenceChange?: (reps: number | null) => void;
    // Clearing the field reports null instead of reverting
    allowEmpty?: boolean;
    error?: boolean;
    className?: string;
    onChange: (reps: number | null) => void;
};

export function RepetitionsField({
    label,
    value,
    min = 0,
    max = undefined,
    reference,
    onReferenceChange,
    allowEmpty = false,
    error,
    className,
    onChange,
}: Props): JSX.Element {
    const { translate } = useContext(I18nSettingsContext);
    // Raw text while editing, so the parent value does not overwrite partial input
    const [input, setInput] = useState<string | null>(null);

    // Invalid input is reverted on the spot. The DOM value is reset by hand because a
    // number input reports "" for things like "-", which React would not overwrite
    const onInputChange = (e: React.ChangeEvent<HTMLInputElement>) => {
        if (!e.target.validity.badInput && e.target.value == "" && allowEmpty) {
            setInput("");
            onChange(null);
            return;
        }

        const reps = Number(e.target.value);
        if (
            e.target.validity.badInput ||
            e.target.value == "" ||
            !Number.isInteger(reps) ||
            reps < min
        ) {
            setInput(null);
            e.target.value = value?.toString() ?? "";
            return;
        }

        setInput(e.target.value);
        onChange(reps);
    };

    const hasReference = reference != null || onReferenceChange != null;
    const displayed = input ?? value ?? "";

    return (
        <TextField
            label={translate(label)}
            error={error}
            type="number"
            size="small"
            className={[
                "centered-field",
                hasReference && "reference-field",
                className,
            ]
                .filter(Boolean)
                .join(" ")}
            value={displayed}
            slotProps={{
                htmlInput: {
                    className: hasReference
                        ? "no-spinner"
                        : "no-spinner text-center",
                    inputMode: "numeric",
                    min,
                    max: max !== undefined ? max : 999,
                    step: 1,
                    style: hasReference
                        ? { width: textWidth(String(displayed)) }
                        : undefined,
                },
                input: {
                    endAdornment: onReferenceChange ? (
                        <ReferenceInput
                            value={reference ?? null}
                            format={String}
                            parse={parseReps}
                            inputMode="numeric"
                            step={1}
                            onChange={onReferenceChange}
                        />
                    ) : reference != null ? (
                        <InputAdornment position="end">
                            {`/${reference}`}
                        </InputAdornment>
                    ) : undefined,
                },
                inputLabel: {
                    // An empty field would otherwise draw the label over the reference
                    shrink: hasReference ? true : undefined,
                },
            }}
            onChange={onInputChange}
            onBlur={() => setInput(null)}
        />
    );
}
