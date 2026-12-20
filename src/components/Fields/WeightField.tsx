import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { InputAdornment, TextField } from "@mui/material";
import { WeightUtils } from "@/utils/WeightUtils";
import React, { JSX, useContext, useState } from "react";
import { textWidth } from "./textWidth";
import { ReferenceInput } from "./ReferenceInput";
import "@/styles/Fields/Fields.css";

const parseWeight = (text: string) => {
    const weight = parseFloat(text);
    return isNaN(weight) || weight < 0 ? null : weight;
};

type Props = {
    value: number | undefined | null;
    // Read-only target shown after the value ("80/100"); the value may exceed it
    reference?: number | null;
    // Makes the reference editable, shown even while empty
    onReferenceChange?: (weight: number | null) => void;
    // Clearing the field reports null instead of reverting
    allowEmpty?: boolean;
    error?: boolean;
    className?: string;
    onChange: (weight: number | null) => void;
};

export function WeightField({
    value,
    reference,
    onReferenceChange,
    allowEmpty = false,
    error,
    className,
    onChange,
}: Props): JSX.Element {
    const { translate, getWeightUnit, settings } =
        useContext(I18nSettingsContext);
    const unit = settings.weightUnit;
    // Raw text while editing, so a rounded parent value does not overwrite what is typed
    const [input, setInput] = useState<string | null>(null);

    // Invalid input is reverted on the spot. The DOM value is reset by hand because a
    // number input reports "" for things like "-", which React would not overwrite
    const onInputChange = (e: React.ChangeEvent<HTMLInputElement>) => {
        if (!e.target.validity.badInput && e.target.value == "" && allowEmpty) {
            setInput("");
            onChange(null);
            return;
        }

        const weight = parseFloat(e.target.value);
        if (e.target.validity.badInput || isNaN(weight) || weight < 0) {
            setInput(null);
            e.target.value = value?.toString() ?? "";
            return;
        }

        setInput(e.target.value);
        onChange(weight);
    };

    // Typed values snap to the step on leaving the field, as the arrow keys move by it
    const onBlur = () => {
        if (input != null && input != "") {
            const weight = parseFloat(input);
            const snapped = WeightUtils.snap(weight, unit);
            if (snapped != weight) {
                onChange(snapped);
            }
        }
        setInput(null);
    };

    const hasReference = reference != null || onReferenceChange != null;
    const displayed =
        input ?? (value == null ? "" : WeightUtils.display(value, unit));

    return (
        <TextField
            label={translate("weight") + " (" + getWeightUnit() + ")"}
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
                    inputMode: "decimal",
                    min: 0,
                    max: 999,
                    step: WeightUtils.step(unit),
                    style: hasReference
                        ? { width: textWidth(String(displayed)) }
                        : undefined,
                },
                input: {
                    endAdornment: onReferenceChange ? (
                        <ReferenceInput
                            value={reference ?? null}
                            format={(w) => String(WeightUtils.display(w, unit))}
                            parse={parseWeight}
                            snap={(w) => WeightUtils.snap(w, unit)}
                            inputMode="decimal"
                            step={WeightUtils.step(unit)}
                            onChange={onReferenceChange}
                        />
                    ) : reference != null ? (
                        <InputAdornment position="end">
                            {`/${WeightUtils.display(reference, unit)}`}
                        </InputAdornment>
                    ) : undefined,
                },
                inputLabel: {
                    // An empty field would otherwise draw the label over the reference
                    shrink: hasReference ? true : undefined,
                },
            }}
            onChange={onInputChange}
            onBlur={onBlur}
        />
    );
}
