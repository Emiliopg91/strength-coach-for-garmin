import { StepGroup, UpdateSteps, WorkoutUtils } from "@/utils/WorkoutUtils";
import { StepScroll } from "@/utils/StepScroll";
import { LoadingIssue, StepType } from "@/utils/backend/models";
import { LoadingIssues } from "../views/LoadingIssues";
import { WorkoutSetLeaf } from "./WorkoutSetLeaf";
import { StepTypeMenu } from "../menus/StepTypeMenu";
import {
    Box,
    Divider,
    FormControl,
    IconButton,
    InputLabel,
    MenuItem,
    Select,
    SelectChangeEvent,
    Stack,
    Tooltip,
    useTheme,
} from "@mui/material";
import { memo, useContext, useId, useState } from "react";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import ArrowUpwardIcon from "@mui/icons-material/ArrowUpward";
import ArrowDownwardIcon from "@mui/icons-material/ArrowDownward";
import ClearIcon from "@mui/icons-material/Clear";
import AddCircleOutlineRoundedIcon from "@mui/icons-material/AddCircleOutlineRounded";
import { ExerciseOption } from "@/context/AppContext";

type Props = {
    group: StepGroup;
    index: number;
    sameLevel: number;
    exercisesCatalog: ExerciseOption[];
    // Must be stable, or every step would re-render on each keystroke
    updateSiblings: UpdateSteps;
    /** What can't be loaded in it, told at its start */
    issues?: LoadingIssue[];
};

function SetGroup({
    group,
    index,
    sameLevel,
    exercisesCatalog,
    updateSiblings,
    issues = [],
}: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const theme = useTheme();
    const lapsLabelId = useId();
    const [addMenuAnchor, setAddMenuAnchor] = useState<HTMLElement | null>(
        null,
    );
    const children = group.wrapped;

    const onLapChanged = (e: SelectChangeEvent<number>) => {
        const laps = e.target.value as number;
        updateSiblings((steps) =>
            WorkoutUtils.replaceStep(steps, index, { ...group, laps }),
        );
    };

    const onMove = (to: number) => {
        updateSiblings((steps) => WorkoutUtils.swapSteps(steps, index, to));
        StepScroll.revealAfterMove(group);
    };

    const onDelete = () => {
        updateSiblings((steps) => WorkoutUtils.removeStep(steps, index));
    };

    // Reads the group from the steps being edited instead of the props, so it stays stable
    const updateChildren: UpdateSteps = (edit) => {
        updateSiblings((steps) =>
            steps.map((step, idx) =>
                idx == index && WorkoutUtils.isStepGroup(step)
                    ? { ...step, wrapped: edit(step.wrapped) }
                    : step,
            ),
        );
    };

    const addStep = (kind: StepType) => {
        const leaf = structuredClone(WorkoutUtils.getDefaultLeaf(kind));
        updateChildren((steps) => [...steps, leaf]);
    };

    const addGroup = () => {
        const nested = structuredClone(WorkoutUtils.DEFAULT_GROUP);
        updateChildren((steps) => [...steps, nested]);
    };

    return (
        <>
            <fieldset
                ref={(element) => StepScroll.register(group, element)}
                style={{
                    backgroundColor: "rgba(0, 0, 0, 0.15)",
                    borderRadius: "10px",
                    padding: "0 8px 4px",
                    marginBottom: "12px",
                    // In the tone of the warning about what can't be loaded in it
                    borderColor:
                        issues.length > 0
                            ? theme.palette.warning.main
                            : undefined,
                }}
            >
                <legend>
                    {/* The legend breaks the border along its whole width, so the actions sit on the same line */}
                    <Box
                        sx={{
                            display: "flex",
                            alignItems: "center",
                            gap: 1,
                            px: 0.5,
                        }}
                    >
                        <FormControl
                            size="small"
                            sx={{
                                minWidth: 100,
                                // Straddles the fieldset border, so it needs an opaque background.
                                // --Paper-overlay is inherited from the dialog's Paper (dark-mode elevation tint).
                                "& .MuiInputBase-root": {
                                    backgroundColor: "background.paper",
                                    backgroundImage: "var(--Paper-overlay)",
                                },
                            }}
                        >
                            <InputLabel id={lapsLabelId}>
                                {translate("repeat")}
                            </InputLabel>
                            <Select
                                labelId={lapsLabelId}
                                value={group.laps}
                                label={translate("repeat")}
                                onChange={onLapChanged}
                                MenuProps={{
                                    slotProps: {
                                        paper: { style: { maxHeight: 300 } },
                                    },
                                }}
                            >
                                {Array.from(
                                    { length: 50 },
                                    (_, i) => i + 1,
                                ).map((n) => (
                                    <MenuItem key={n} value={n}>
                                        {n}
                                    </MenuItem>
                                ))}
                            </Select>
                        </FormControl>
                        <Box sx={{ display: "flex", gap: 0.5 }}>
                            <Tooltip title={translate("move_up")}>
                                <span>
                                    <IconButton
                                        size="small"
                                        color="inherit"
                                        disabled={index == 0}
                                        onClick={() => onMove(index - 1)}
                                    >
                                        <ArrowUpwardIcon fontSize="small" />
                                    </IconButton>
                                </span>
                            </Tooltip>
                            <Tooltip title={translate("move_down")}>
                                <span>
                                    <IconButton
                                        size="small"
                                        color="inherit"
                                        disabled={index == sameLevel - 1}
                                        onClick={() => onMove(index + 1)}
                                    >
                                        <ArrowDownwardIcon fontSize="small" />
                                    </IconButton>
                                </span>
                            </Tooltip>
                            <Tooltip title={translate("add_step")}>
                                <IconButton
                                    size="small"
                                    onClick={(e) =>
                                        setAddMenuAnchor(e.currentTarget)
                                    }
                                >
                                    <AddCircleOutlineRoundedIcon fontSize="small" />
                                </IconButton>
                            </Tooltip>
                            <StepTypeMenu
                                anchor={addMenuAnchor}
                                onClose={() => setAddMenuAnchor(null)}
                                onSelect={addStep}
                                onSelectGroup={addGroup}
                            />
                            <Tooltip title={translate("delete")}>
                                <span>
                                    <IconButton
                                        size="small"
                                        color="error"
                                        disabled={sameLevel <= 1}
                                        onClick={onDelete}
                                    >
                                        <ClearIcon fontSize="small" />
                                    </IconButton>
                                </span>
                            </Tooltip>
                        </Box>
                    </Box>
                </legend>
                <LoadingIssues issues={issues} />
                <Stack
                    divider={
                        <Divider
                            flexItem
                            sx={{
                                borderBottomWidth: 2,
                                borderColor: "rgba(255, 255, 255, 0.25)",
                            }}
                        />
                    }
                >
                    {children.map((child, idx) =>
                        WorkoutUtils.isStepGroup(child) ? (
                            // Nested repeat; the spacing keeps its legend clear of the dividers
                            <Box key={`group-${idx}`} sx={{ pt: 1 }}>
                                <WorkoutSetGroup
                                    group={child}
                                    index={idx}
                                    exercisesCatalog={exercisesCatalog}
                                    sameLevel={children.length}
                                    updateSiblings={updateChildren}
                                />
                            </Box>
                        ) : (
                            <WorkoutSetLeaf
                                key={`leaf-${idx}`}
                                leaf={child}
                                index={idx}
                                exercisesCatalog={exercisesCatalog}
                                sameLevel={children.length}
                                updateSiblings={updateChildren}
                            />
                        ),
                    )}
                </Stack>
            </fieldset>
        </>
    );
}

// Nested groups also go through the memoized component
export const WorkoutSetGroup = memo(SetGroup);
