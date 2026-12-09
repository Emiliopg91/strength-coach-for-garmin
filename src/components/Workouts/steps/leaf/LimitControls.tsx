import { RepetitionsField } from "@/components/Fields/RepetitionsField";
import { WeightField } from "@/components/Fields/WeightField";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { LeafErrors, LeafStep } from "@/utils/WorkoutUtils";
import {
    FormControl,
    InputAdornment,
    InputLabel,
    MenuItem,
    Select,
    SelectChangeEvent,
    TextField,
    Tooltip,
} from "@mui/material";
import { useContext, useId } from "react";
import { LimitType, LoadType } from "./types";

type Props = {
    leaf: LeafStep;
    isActive: boolean;
    errors: LeafErrors;
    limit: LimitType;
    loadType: LoadType;
    /** Text of the time field: what is being typed, or the stored time */
    timeValue: string;
    /** Load the percentage resolves to, shown next to it */
    percentPreview: string | null;
    onLimitChange: (e: SelectChangeEvent<number>) => void;
    onRepsChange: (reps: number | null) => void;
    onTimeChange: (e: React.ChangeEvent<HTMLInputElement>) => void;
    onTimeBlur: () => void;
    onLoadTypeChange: (e: SelectChangeEvent<number>) => void;
    onWeightChange: (weight: number | null) => void;
    onPercentChange: (e: React.ChangeEvent<HTMLInputElement>) => void;
};

/** Limit of the step (time, lap or reps) and, for active steps, its load. */
export function LimitControls({
    leaf,
    isActive,
    errors,
    limit,
    loadType,
    timeValue,
    percentPreview,
    onLimitChange,
    onRepsChange,
    onTimeChange,
    onTimeBlur,
    onLoadTypeChange,
    onWeightChange,
    onPercentChange,
}: Props) {
    const { translate, getWeightUnit } = useContext(I18nSettingsContext);
    const limitLabelId = useId();
    const loadLabelId = useId();

    return (
        <>
            <FormControl size="small" sx={{ width: 140 }}>
                <InputLabel id={limitLabelId}>
                    {translate("step_limit_type")}
                </InputLabel>
                <Select
                    labelId={limitLabelId}
                    value={limit}
                    label={translate("step_limit_type")}
                    onChange={onLimitChange}
                    MenuProps={{
                        slotProps: { paper: { style: { maxHeight: 300 } } },
                    }}
                >
                    <MenuItem value={LimitType.Time}>
                        {translate("limit_type_time")}
                    </MenuItem>
                    <MenuItem value={LimitType.Lap}>
                        {translate("limit_type_lap")}
                    </MenuItem>
                    {isActive && (
                        <MenuItem value={LimitType.Reps}>
                            {translate("limit_type_reps")}
                        </MenuItem>
                    )}
                </Select>
            </FormControl>

            {isActive && limit == LimitType.Reps && (
                <RepetitionsField
                    label="repetitions"
                    value={leaf.reps}
                    min={1}
                    error={errors.reps}
                    onChange={onRepsChange}
                    sx={{ width: 100 }}
                />
            )}
            {limit == LimitType.Time && (
                <TextField
                    label={translate("time") + " (MM:SS)"}
                    error={errors.time}
                    size="small"
                    sx={{ width: 120 }}
                    value={timeValue}
                    placeholder="00:00"
                    slotProps={{
                        htmlInput: {
                            inputMode: "numeric",
                        },
                    }}
                    onChange={onTimeChange}
                    onBlur={onTimeBlur}
                />
            )}

            {isActive && (
                <FormControl size="small" sx={{ width: 150 }}>
                    <InputLabel id={loadLabelId}>
                        {translate("load_type")}
                    </InputLabel>
                    <Select
                        labelId={loadLabelId}
                        value={loadType}
                        label={translate("load_type")}
                        onChange={onLoadTypeChange}
                    >
                        <MenuItem value={LoadType.Bodyweight}>
                            {translate("load_type_bodyweight")}
                        </MenuItem>
                        <MenuItem value={LoadType.Weight}>
                            {getWeightUnit()}
                        </MenuItem>
                        <MenuItem
                            value={LoadType.OneRmPercent}
                            // Percentages resolve against the 1RM of the exercise
                            disabled={leaf.ex_cat == null || leaf.ex_id == null}
                        >
                            {"% " + translate("rm")}
                        </MenuItem>
                    </Select>
                </FormControl>
            )}
            {isActive && loadType == LoadType.Weight && (
                <WeightField
                    allowEmpty
                    error={errors.weight}
                    value={leaf.weight}
                    onChange={onWeightChange}
                    sx={{ width: 100 }}
                />
            )}
            {isActive && loadType == LoadType.OneRmPercent && (
                <Tooltip title={translate("one_rm_pct_hint")}>
                    <TextField
                        label={"% " + translate("rm")}
                        error={errors.oneRmPct}
                        size="small"
                        sx={{ width: 170 }}
                        value={leaf.one_rm_pct || ""}
                        slotProps={{
                            htmlInput: {
                                inputMode: "numeric",
                                style: { textAlign: "center" },
                            },
                            input: {
                                endAdornment:
                                    percentPreview != null ? (
                                        <InputAdornment
                                            position="end"
                                            sx={{ ml: 0 }}
                                        >
                                            {percentPreview}
                                        </InputAdornment>
                                    ) : undefined,
                            },
                        }}
                        onChange={onPercentChange}
                    />
                </Tooltip>
            )}
        </>
    );
}
