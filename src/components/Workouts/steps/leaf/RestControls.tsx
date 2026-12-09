import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import {
    Box,
    FormControl,
    InputLabel,
    MenuItem,
    Select,
    SelectChangeEvent,
    TextField,
} from "@mui/material";
import { useContext, useId } from "react";
import { RestType } from "./types";

type Props = {
    restType: RestType;
    error: boolean;
    /** Text of the rest time field: what is being typed, or the stored rest */
    timeValue: string;
    onRestTypeChange: (e: SelectChangeEvent<number>) => void;
    onRestTimeChange: (e: React.ChangeEvent<HTMLInputElement>) => void;
    onRestTimeBlur: () => void;
};

/** Rest after the step: none, until the lap button, or a time. */
export function RestControls({
    restType,
    error,
    timeValue,
    onRestTypeChange,
    onRestTimeChange,
    onRestTimeBlur,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const labelId = useId();

    // The rest type and its time wrap together, never one on each line
    return (
        <Box sx={{ display: "flex", gap: 1, flexShrink: 0 }}>
            <FormControl size="small" sx={{ width: 140 }}>
                <InputLabel id={labelId}>{translate("step_rest")}</InputLabel>
                <Select
                    labelId={labelId}
                    value={restType}
                    label={translate("step_rest")}
                    onChange={onRestTypeChange}
                >
                    <MenuItem value={RestType.None}>
                        {translate("rest_none")}
                    </MenuItem>
                    <MenuItem value={RestType.Lap}>
                        {translate("limit_type_lap")}
                    </MenuItem>
                    <MenuItem value={RestType.Time}>
                        {translate("limit_type_time")}
                    </MenuItem>
                </Select>
            </FormControl>
            {restType == RestType.Time && (
                <TextField
                    label={translate("time") + " (MM:SS)"}
                    error={error}
                    size="small"
                    sx={{ width: 120 }}
                    value={timeValue}
                    placeholder="00:00"
                    slotProps={{
                        htmlInput: {
                            inputMode: "numeric",
                        },
                    }}
                    onChange={onRestTimeChange}
                    onBlur={onRestTimeBlur}
                />
            )}
        </Box>
    );
}
