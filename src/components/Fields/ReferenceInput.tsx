import { InputAdornment } from "@mui/material";
import React, { JSX, useState } from "react";

type Props = {
    value: number | null;
    // Text shown for a stored value
    format: (value: number) => string;
    // Number typed, or null when the text is not a valid one
    parse: (text: string) => number | null;
    // Adjusts a typed value on leaving the field
    snap?: (value: number) => number;
    inputMode: "numeric" | "decimal";
    step: number;
    // Fixed text between the value of the field and the reference
    separator?: string;
    // Fixed text after the reference, such as its unit
    suffix?: string;
    onChange: (value: number | null) => void;
};

/** Editable "/reference" after the value of a field, which clears to null. The separator can be
 * another fixed text, such as the "x" between reps and weight. */
export function ReferenceInput({
    value,
    format,
    parse,
    snap,
    inputMode,
    step,
    separator = "/",
    suffix,
    onChange,
}: Props): JSX.Element {
    // Raw text while editing, so the parent value does not overwrite partial input
    const [input, setInput] = useState<string | null>(null);

    // Invalid input is reverted on the spot, resetting the DOM value by hand as in the fields
    const onInputChange = (e: React.ChangeEvent<HTMLInputElement>) => {
        if (!e.target.validity.badInput && e.target.value == "") {
            setInput("");
            onChange(null);
            return;
        }

        const parsed = parse(e.target.value);
        if (e.target.validity.badInput || parsed == null) {
            setInput(null);
            e.target.value = value == null ? "" : format(value);
            return;
        }

        setInput(e.target.value);
        onChange(parsed);
    };

    const onBlur = () => {
        if (snap && input != null && input != "") {
            const parsed = parse(input);
            if (parsed != null && snap(parsed) != parsed) {
                onChange(snap(parsed));
            }
        }
        setInput(null);
    };

    const displayed = input ?? (value == null ? "" : format(value));

    return (
        <InputAdornment position="end" sx={{ ml: 0 }}>
            {separator}
            <input
                className="no-spinner reference-input"
                type="number"
                inputMode={inputMode}
                min={0}
                max={999}
                step={step}
                value={displayed}
                style={{
                    width: `calc(${Math.max(displayed.length, 1)}ch + 1px)`,
                }}
                onChange={onInputChange}
                onBlur={onBlur}
            />
            {suffix && <span style={{ marginLeft: "0.3ch" }}>{suffix}</span>}
        </InputAdornment>
    );
}
