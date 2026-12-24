import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { FormControl, InputLabel, MenuItem, Select } from "@mui/material";
import { useContext, useId } from "react";

type Props = {
    rampUp: boolean;
    onChange: (rampUp: boolean) => void;
};

/** Whether a warm-up is a single set or ramp-up sets towards the working weight. */
export function WarmupTypeSelect({ rampUp, onChange }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const labelId = useId();

    return (
        <FormControl size="small" className="step-warmup-type">
            <InputLabel id={labelId}>{translate("warmup_type")}</InputLabel>
            <Select
                labelId={labelId}
                value={rampUp ? "ramp_up" : "normal"}
                label={translate("warmup_type")}
                onChange={(e) => onChange(e.target.value == "ramp_up")}
            >
                <MenuItem value="normal">
                    {translate("warmup_type_normal")}
                </MenuItem>
                <MenuItem value="ramp_up">
                    {translate("warmup_type_ramp_up")}
                </MenuItem>
            </Select>
        </FormControl>
    );
}
