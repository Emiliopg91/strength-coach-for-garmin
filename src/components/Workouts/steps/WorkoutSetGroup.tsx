import { StepGroup, UpdateSteps, WorkoutUtils } from "@/utils/WorkoutUtils";
import { StepScroll } from "@/utils/StepScroll";
import { LoadingIssue, StepType } from "@/utils/backend/models";
import { LoadingIssues } from "../views/LoadingIssues";
import { WorkoutSetLeaf } from "./WorkoutSetLeaf";
import { StepTypeMenu } from "../menus/StepTypeMenu";
import {
    Divider,
    FormControl,
    IconButton,
    InputLabel,
    MenuItem,
    Select,
    SelectChangeEvent,
    Stack,
    Tooltip,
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
                className={`step-frame step-group${issues.length > 0 ? " has-issues" : ""}`}
            >
                <legend>
                    {/* The legend breaks the border along its whole width, so the actions sit on the same line */}
                    <div className="step-group-bar">
                        <FormControl size="small" className="step-group-laps">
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
                                        paper: { className: "select-menu" },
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
                        <div className="step-group-actions">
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
                        </div>
                    </div>
                </legend>
                <LoadingIssues issues={issues} />
                <Stack divider={<Divider flexItem className="step-divider" />}>
                    {children.map((child, idx) =>
                        WorkoutUtils.isStepGroup(child) ? (
                            // Nested repeat; the spacing keeps its legend clear of the dividers
                            <div key={`group-${idx}`} className="step-nested">
                                <WorkoutSetGroup
                                    group={child}
                                    index={idx}
                                    exercisesCatalog={exercisesCatalog}
                                    sameLevel={children.length}
                                    updateSiblings={updateChildren}
                                />
                            </div>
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
