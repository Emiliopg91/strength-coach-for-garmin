import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { InputAdornment, TextField, Tooltip } from "@mui/material";
import { useContext } from "react";

type Props = {
    value: number | null;
    error: boolean;
    /** Whether it loads a warm-up, whose weight never goes over the percentage */
    warmup: boolean;
    /** Load the percentage resolves to, shown next to it */
    preview: string | null;
    /** Clearing the field gives 0, invalid until a value is typed */
    onChange: (pct: number) => void;
};

/** Percentage of the 1RM a step is loaded with. */
export function PercentField({
    value,
    error,
    warmup,
    preview,
    onChange,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);

    // Integers only
    const onInputChange = (e: React.ChangeEvent<HTMLInputElement>) => {
        const text = e.target.value;
        if (/^\d{0,3}$/.test(text)) {
            onChange(text == "" ? 0 : parseInt(text));
        }
    };

    return (
        <Tooltip
            title={translate(warmup ? "warmup_pct_hint" : "one_rm_pct_hint")}
        >
            <TextField
                label={"% " + translate("rm")}
                error={error}
                size="small"
                className="step-percent"
                value={value || ""}
                slotProps={{
                    htmlInput: {
                        inputMode: "numeric",
                        className: "text-center",
                    },
                    input: {
                        endAdornment:
                            preview != null ? (
                                <InputAdornment position="end">
                                    {preview}
                                </InputAdornment>
                            ) : undefined,
                    },
                }}
                onChange={onInputChange}
            />
        </Tooltip>
    );
}
