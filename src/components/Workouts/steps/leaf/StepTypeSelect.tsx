import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { StepType } from "@/utils/backend/models";
import {
    FormControl,
    InputLabel,
    MenuItem,
    Select,
    SelectChangeEvent,
} from "@mui/material";
import { useContext, useId } from "react";

type Props = {
    value: StepType;
    onChange: (e: SelectChangeEvent<string>) => void;
};

export function StepTypeSelect({ value, onChange }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const labelId = useId();

    return (
        <FormControl size="small" className="step-type">
            <InputLabel id={labelId}>{translate("step_type")}</InputLabel>
            <Select
                labelId={labelId}
                value={value}
                label={translate("step_type")}
                onChange={onChange}
                MenuProps={{
                    slotProps: { paper: { className: "select-menu" } },
                }}
            >
                <MenuItem value={StepType.Exercise}>
                    {translate("step_type_exercise")}
                </MenuItem>
                <MenuItem value={StepType.Warmup}>
                    {translate("step_type_warmup")}
                </MenuItem>
                <MenuItem value={StepType.Cooldown}>
                    {translate("step_type_cooldown")}
                </MenuItem>
                <MenuItem value={StepType.Recovery}>
                    {translate("step_type_recovery")}
                </MenuItem>
                <MenuItem value={StepType.Rest}>
                    {translate("step_type_rest")}
                </MenuItem>
                <MenuItem value={StepType.Other}>
                    {translate("step_type_other")}
                </MenuItem>
            </Select>
        </FormControl>
    );
}
