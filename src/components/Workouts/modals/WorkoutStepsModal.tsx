import {
    LoadingIssue,
    PercentLoadBase,
    StepType,
    Workout,
    WorkoutDetails,
} from "@/utils/backend/models";
import {
    Box,
    Button,
    FormControlLabel,
    Switch,
    TextField,
    Tooltip,
    useTheme,
} from "@mui/material";
import { useContext, useEffect, useEffectEvent, useState } from "react";
import { WorkoutUtils } from "@/utils/WorkoutUtils";
import { WorkoutSetGroup } from "../steps/WorkoutSetGroup";
import { WorkoutSetLeaf } from "../steps/WorkoutSetLeaf";
import { StepScroll } from "@/utils/StepScroll";
import { LoadingIssues } from "../views/LoadingIssues";
import { StepTypeMenu } from "../menus/StepTypeMenu";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BackendClient } from "@/utils/backend/client";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { AppContext } from "@/context/AppContext";
import { Modal } from "@/components/Dialogs/Modal";
import { ExercisesMuscleModel } from "@/components/Exercises/charts/ExercisesMuscleModel";

type Props = {
    workout: WorkoutDetails;
    isEdit: boolean;
    onClose: () => void;
};

// Each body model is 200 * scale px wide and twice as tall: about as tall as the notes and the
// estimates beside it
const MUSCLE_MODEL_SCALE = 0.3;

export function WorkoutStepsModal({ workout, isEdit, onClose }: Props) {
    const withLoading = useLoadingTask();
    const {
        translate,
        fromKg,
        toKg,
        formatDuration,
        formatNumber,
        getWeightUnit,
    } = useContext(I18nSettingsContext);
    const { exercisesCatalog: fullCatalog, reloadCatalog } =
        useContext(AppContext);
    // Null until loaded: steps loaded with a percentage show their last saved load meanwhile
    const [loadBases, setLoadBases] = useState<PercentLoadBase[] | null>(null);
    const [autoNotes, setAutoNotes] = useState(workout.autoNotes);
    // Exercise notes only reach the steps of workouts with progression, so they aren't offered as
    // the placeholder of the step notes otherwise. The 1RM lets percentage loads be previewed, and
    // the steps of exercises with equipment get their notes generated if the workout has them on
    const exercisesCatalog = fullCatalog.map((e) => {
        const base = loadBases?.find(
            (b) => b.exCat == e.exCat && b.exId == e.exId,
        );
        return {
            ...e,
            notes: workout.progression ? e.notes : null,
            oneRm: loadBases ? (base?.oneRm ?? null) : undefined,
            increment: base?.increment,
            autoNotes: autoNotes && e.equipped,
        };
    });

    const fetchExerciseData = useEffectEvent(() => {
        // Which exercises have their notes generated may have changed since it was loaded
        reloadCatalog();
        withLoading(BackendClient.getPercentLoadBases()).then(setLoadBases);
    });

    useEffect(() => {
        fetchExerciseData();
    }, []);

    const [name, setName] = useState(workout?.name);
    const [notes, setNotes] = useState(workout?.notes);
    const [originalNotes] = useState(() => workout?.notes);
    // Rests are edited as an option of the step before them
    const [originalSteps] = useState(() =>
        JSON.stringify(
            WorkoutUtils.foldRests(
                WorkoutUtils.parseWorkoutSteps(workout!.steps, fromKg),
            ),
        ),
    );
    const [steps, setSteps] = useState(() =>
        WorkoutUtils.foldRests(
            WorkoutUtils.parseWorkoutSteps(workout!.steps, fromKg),
        ),
    );
    const [loadingIssues, setLoadingIssues] = useState(workout.loadingIssues);
    // With automatic notes and some exercise with equipment, the backend writes the summary of it
    const generatedNotes = WorkoutUtils.stepExercises(steps).some(
        ({ exCat, exId }) =>
            exercisesCatalog.find((e) => e.exCat == exCat && e.exId == exId)
                ?.autoNotes,
    );
    // What is asked about, without the notes so typing them doesn't ask again
    const loadedSteps = JSON.stringify(
        WorkoutUtils.withPercentLoads(
            WorkoutUtils.toWorkoutSteps(steps, toKg),
            loadBases ?? [],
        ).map((step) => ({ ...step, notes: null })),
    );

    // Debounced, and only the answer to the latest steps counts
    useEffect(() => {
        let current = true;
        const timer = setTimeout(() => {
            BackendClient.getLoadingIssues(JSON.parse(loadedSteps))
                .then((issues: LoadingIssue[]) => {
                    if (current) {
                        setLoadingIssues(issues);
                    }
                })
                .catch(() => console.warn("Could not check the equipment"));
        }, 300);
        return () => {
            current = false;
            clearTimeout(timer);
        };
    }, [loadedSteps]);

    const theme = useTheme();
    // What can't be loaded, at the start of the step it is in. Only those with some, so the rest keep
    // their props and don't re-render
    const offsets = WorkoutUtils.stepOffsets(steps);
    const stepIssues = steps.map((_, idx) => {
        const issues = loadingIssues.filter((issue) =>
            issue.steps.some(
                (step) => step >= offsets[idx] && step < offsets[idx + 1],
            ),
        );
        return issues.length > 0 ? issues : undefined;
    });

    const [addMenuAnchor, setAddMenuAnchor] = useState<HTMLElement | null>(
        null,
    );
    const valid = name.trim().length > 0 && WorkoutUtils.validateSteps(steps);
    const changed =
        name.trim() != workout.name ||
        (notes ?? "") != (originalNotes ?? "") ||
        autoNotes != workout.autoNotes ||
        JSON.stringify(steps) != originalSteps;
    const canSave = valid && (!isEdit || changed);

    // Added at the end, out of sight of the buttons at the top: scrolled to, as a moved step
    const addGroup = () => {
        const group = structuredClone(WorkoutUtils.DEFAULT_GROUP);
        setSteps([...steps, group]);
        StepScroll.revealAfterMove(group);
    };

    const addStep = (kind: StepType) => {
        const leaf = structuredClone(WorkoutUtils.getDefaultLeaf(kind));
        setSteps([...steps, leaf]);
        StepScroll.revealAfterMove(leaf);
    };

    const saveWorkout = () => {
        if (canSave) {
            // A new workout goes with id 0 and gets its own once stored
            const newWorkout: Workout = {
                id: isEdit ? workout.id : 0,
                enabled: workout.enabled,
                progression: workout.progression,
                autoNotes,
                name: name.trim(),
                steps: WorkoutUtils.toWorkoutSteps(steps, toKg),
                notes,
                connectId: null,
                connectCreatedTime: null,
            };
            withLoading(BackendClient.saveWorkout(isEdit, newWorkout)).then(
                () => {
                    onClose();
                },
            );
        }
    };

    const onNameChange = (e: React.ChangeEvent<HTMLInputElement>) => {
        const name = e.target.value;
        setName(name);
    };

    return (
        <>
            {exercisesCatalog.length > 0 && (
                <Modal
                    size="md"
                    onClose={onClose}
                    header={
                        <TextField
                            placeholder={translate("workout")}
                            error={name.trim().length == 0}
                            onChange={onNameChange}
                            value={name}
                            size="small"
                            fullWidth
                        ></TextField>
                    }
                    body={
                        <>
                            {/* Pinned to the top of the dialog content once scrolled past; the
                                negative offset covers its padding, the background the steps below.
                                The model sits right of the notes and estimates, so it doesn't push
                                the steps down */}
                            <Box
                                // Covers the top of the scrolled steps, as StepScroll knows
                                data-sticky-header
                                sx={{
                                    position: "sticky",
                                    top: -16,
                                    zIndex: 2,
                                    pb: 1,
                                    mb: 2,
                                    display: "flex",
                                    alignItems: "center",
                                    gap: 2,
                                    bgcolor: "background.paper",
                                    backgroundImage: "var(--Paper-overlay)",
                                }}
                            >
                                <Box sx={{ flex: 1, minWidth: 0, pt: 1 }}>
                                    <Tooltip
                                        title={
                                            generatedNotes
                                                ? translate(
                                                      "auto_notes_workout_hint",
                                                  )
                                                : ""
                                        }
                                    >
                                        <TextField
                                            label={translate(
                                                generatedNotes
                                                    ? "auto_notes"
                                                    : "notes",
                                            )}
                                            type="text"
                                            maxRows={1}
                                            size="small"
                                            fullWidth
                                            sx={{ marginBottom: "12px" }}
                                            disabled={generatedNotes}
                                            value={notes ?? ""}
                                            slotProps={{
                                                htmlInput: {
                                                    maxLength: 200,
                                                },
                                            }}
                                            onChange={(e) =>
                                                setNotes(e.target.value)
                                            }
                                        />
                                    </Tooltip>
                                    {/* The actions sit right of the estimates, so they stay at hand
                                        while the steps scroll under the pinned bar */}
                                    <Box
                                        sx={{
                                            display: "flex",
                                            alignItems: "center",
                                            gap: 1,
                                        }}
                                    >
                                        <Box sx={{ flex: 1, minWidth: 0 }}>
                                            {translate("estimated_time") +
                                                ": " +
                                                formatDuration(
                                                    WorkoutUtils.calculateTime(
                                                        steps,
                                                        fullCatalog,
                                                    ),
                                                )}
                                            <br />
                                            {translate("estimated_weight") +
                                                ": " +
                                                formatNumber(
                                                    WorkoutUtils.calculateWeight(
                                                        steps,
                                                    ),
                                                    1,
                                                ) +
                                                " " +
                                                getWeightUnit()}
                                        </Box>
                                        <Tooltip
                                            title={translate(
                                                "auto_notes_switch_hint",
                                            )}
                                        >
                                            <FormControlLabel
                                                label={translate("auto_notes")}
                                                sx={{ whiteSpace: "nowrap" }}
                                                control={
                                                    <Switch
                                                        checked={autoNotes}
                                                        onChange={(e) =>
                                                            setAutoNotes(
                                                                e.target
                                                                    .checked,
                                                            )
                                                        }
                                                    />
                                                }
                                            />
                                        </Tooltip>
                                        <Button
                                            variant="contained"
                                            onClick={(e) =>
                                                setAddMenuAnchor(
                                                    e.currentTarget,
                                                )
                                            }
                                        >
                                            {translate("add")}
                                        </Button>
                                        <StepTypeMenu
                                            anchor={addMenuAnchor}
                                            onClose={() =>
                                                setAddMenuAnchor(null)
                                            }
                                            onSelect={addStep}
                                            onSelectGroup={addGroup}
                                        />
                                        <Button
                                            color="success"
                                            variant="contained"
                                            onClick={saveWorkout}
                                            disabled={!canSave}
                                        >
                                            {translate("save_workout")}
                                        </Button>
                                    </Box>
                                </Box>
                                <ExercisesMuscleModel
                                    exercises={WorkoutUtils.stepExercises(
                                        steps,
                                    )}
                                    scale={MUSCLE_MODEL_SCALE}
                                />
                            </Box>
                            {steps.map((step, idx) =>
                                WorkoutUtils.isStepGroup(step) ? (
                                    <WorkoutSetGroup
                                        group={step}
                                        index={idx}
                                        sameLevel={steps.length}
                                        exercisesCatalog={exercisesCatalog}
                                        key={`group-${idx}`}
                                        updateSiblings={setSteps}
                                        issues={stepIssues[idx]}
                                    />
                                ) : (
                                    // Same frame as a group, without the repeat legend
                                    <fieldset
                                        key={`leaf-${idx}`}
                                        style={{
                                            backgroundColor:
                                                "rgba(0, 0, 0, 0.15)",
                                            borderRadius: "10px",
                                            padding: "0 8px",
                                            marginBottom: "12px",
                                            borderColor: stepIssues[idx]
                                                ? theme.palette.warning.main
                                                : undefined,
                                        }}
                                    >
                                        <LoadingIssues
                                            issues={stepIssues[idx] ?? []}
                                        />
                                        <WorkoutSetLeaf
                                            leaf={step}
                                            index={idx}
                                            sameLevel={steps.length}
                                            exercisesCatalog={exercisesCatalog}
                                            updateSiblings={setSteps}
                                        />
                                    </fieldset>
                                ),
                            )}
                        </>
                    }
                />
            )}
        </>
    );
}
