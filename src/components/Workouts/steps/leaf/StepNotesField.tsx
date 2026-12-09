import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { TextField } from "@mui/material";
import { useContext } from "react";

type Props = {
    value: string;
    /** Notes of the exercise, shown while the step has none */
    placeholder: string | undefined;
    onChange: (notes: string) => void;
};

export function StepNotesField({ value, placeholder, onChange }: Props) {
    const { translate } = useContext(I18nSettingsContext);

    return (
        <TextField
            label={translate("notes")}
            type="text"
            maxRows={1}
            size="small"
            sx={{ flex: 1, minWidth: 200 }}
            value={value}
            placeholder={placeholder}
            slotProps={{
                htmlInput: {
                    maxLength: 200,
                },
                // Keep the label shrunk so the exercise notes placeholder is visible
                inputLabel: placeholder ? { shrink: true } : undefined,
            }}
            onChange={(e) => onChange(e.target.value)}
        />
    );
}
