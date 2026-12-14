import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { TextField, Tooltip } from "@mui/material";
import { useContext } from "react";

type Props = {
    value: string;
    /** Notes of the exercise, shown while the step has none */
    placeholder: string | undefined;
    /** Written by the backend when saving, so they can't be edited */
    generated: boolean;
    onChange: (notes: string) => void;
};

export function StepNotesField({
    value,
    placeholder,
    generated,
    onChange,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);

    return (
        <Tooltip title={generated ? translate("auto_notes_hint") : ""}>
            <TextField
                label={translate(generated ? "auto_notes" : "notes")}
                type="text"
                maxRows={1}
                size="small"
                sx={{
                    flex: 1,
                    minWidth: 200,
                    ...(generated && {
                        "& input": { color: "text.secondary" },
                    }),
                }}
                value={value}
                placeholder={placeholder}
                slotProps={{
                    htmlInput: {
                        maxLength: 200,
                        readOnly: generated,
                    },
                    // Keep the label shrunk so the exercise notes placeholder is visible
                    inputLabel: placeholder ? { shrink: true } : undefined,
                }}
                onChange={(e) => onChange(e.target.value)}
            />
        </Tooltip>
    );
}
