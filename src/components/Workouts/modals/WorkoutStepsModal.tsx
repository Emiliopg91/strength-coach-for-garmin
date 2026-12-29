import {
    LoadingIssue,
    PercentLoadBase,
    StepType,
    Workout,
    WorkoutDetails,
} from "@/utils/backend/models";
import { Button, MenuItem, TextField, Tooltip } from "@mui/material";
import { useContext, useEffect, useEffectEvent, useState } from "react";
import { WorkoutUtils } from "@/utils/WorkoutUtils";
import { WorkoutSetGroup } from "../steps/WorkoutSetGroup";
import { WorkoutSetLeaf } from "../steps/WorkoutSetLeaf";
import { StepScroll } from "@/utils/StepScroll";
import { LoadingIssues } from "../views/LoadingIssues";
import { StepTypeMenu } from "../menus/StepTypeMenu";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BackendClient } from "@/utils/backend/client";
import { useBackendList } from "@/hooks/useBackendList";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { AppContext } from "@/context/AppContext";
import { Modal } from "@/components/Dialogs/Modal";
import { ExercisesMuscleModel } from "@/components/Exercises/charts/ExercisesMuscleModel";
import "@/styles/Workouts/WorkoutSteps.css";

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
    const {
        exercisesCatalog: fullCatalog,
        reloadCatalog,
        reloadUnloadableWorkouts,
    } = useContext(AppContext);
    // Null until loaded: steps loaded with a percentage show their last saved load meanwhile
    const [loadBases, setLoadBases] = useState<PercentLoadBase[] | null>(null);
    const [zones] = useBackendList(BackendClient.getEquipmentZones, []);
    const [zone, setZone] = useState(workout.zone);
    // Exercise notes only reach the steps of workouts with progression, so they aren't offered as
    // the placeholder of the step notes otherwise. The 1RM lets percentage loads be previewed, and
    // the steps of exercises with equipment in the zone of the workout get their notes generated
    const exercisesCatalog = fullCatalog.map((e) => {
        const base = loadBases?.find(
            (b) => b.exCat == e.exCat && b.exId == e.exId,
        );
        return {
            ...e,
            notes: workout.progression ? e.notes : null,
            oneRm: loadBases ? (base?.oneRm ?? null) : undefined,
            increment: base?.increment,
            zone,
            autoNotes: zone != null && e.zones.includes(zone),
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
    // Rests are edited as an option of the step before them, and the sets of a warm-up as a single step
    const [originalSteps] = useState(() =>
        JSON.stringify(
            WorkoutUtils.foldSteps(
                WorkoutUtils.parseWorkoutSteps(workout!.steps, fromKg),
            ),
        ),
    );
    const [steps, setSteps] = useState(() =>
        WorkoutUtils.foldSteps(
            WorkoutUtils.parseWorkoutSteps(workout!.steps, fromKg),
        ),
    );
    const [loadingIssues, setLoadingIssues] = useState(workout.loadingIssues);
    // With a zone and some exercise with equipment in it, the backend writes the summary of it
    const generatedNotes = WorkoutUtils.stepExercises(steps).some(
        ({ exCat, exId }) =>
            exercisesCatalog.find((e) => e.exCat == exCat && e.exId == exId)
                ?.autoNotes,
    );
    // What is asked about, without the notes so typing them doesn't ask again
    const loadedSteps = JSON.stringify(
        WorkoutUtils.toWorkoutSteps(steps, toKg).map((step) => ({
            ...step,
            notes: null,
        })),
    );

    // Debounced, and only the answer to the latest steps counts
    useEffect(() => {
        let current = true;
        const timer = setTimeout(() => {
            BackendClient.getLoadingIssues(zone, JSON.parse(loadedSteps))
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
    }, [zone, loadedSteps]);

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
        zone != workout.zone ||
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
                zone,
                name: name.trim(),
                steps: WorkoutUtils.toWorkoutSteps(steps, toKg),
                notes,
                connectId: null,
                connectCreatedTime: null,
            };
            withLoading(BackendClient.saveWorkout(isEdit, newWorkout)).then(
                () => {
                    reloadUnloadableWorkouts();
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
                            <div
                                // Covers the top of the scrolled steps, as StepScroll knows
                                data-sticky-header
                                className="steps-header"
                            >
                                <div className="steps-header-fields">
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
                                            className="steps-notes"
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
                                    <div className="steps-summary">
                                        <div className="steps-estimates">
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
                                                    0,
                                                ) +
                                                " " +
                                                getWeightUnit()}
                                        </div>
                                        {zones.length > 0 && (
                                            <Tooltip
                                                title={translate(
                                                    "workout_zone_hint",
                                                )}
                                            >
                                                <TextField
                                                    select
                                                    size="small"
                                                    label={translate("zone")}
                                                    className="steps-zone"
                                                    // Ids start at 1
                                                    value={zone ?? 0}
                                                    onChange={(e) =>
                                                        setZone(
                                                            Number(
                                                                e.target.value,
                                                            ) || null,
                                                        )
                                                    }
                                                >
                                                    <MenuItem value={0}>
                                                        {translate("no_zone")}
                                                    </MenuItem>
                                                    {zones.map(
                                                        ({ id, name }) => (
                                                            <MenuItem
                                                                key={id}
                                                                value={id}
                                                            >
                                                                {name}
                                                            </MenuItem>
                                                        ),
                                                    )}
                                                </TextField>
                                            </Tooltip>
                                        )}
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
                                    </div>
                                </div>
                                <ExercisesMuscleModel
                                    exercises={WorkoutUtils.stepExercises(
                                        steps,
                                    )}
                                    scale={MUSCLE_MODEL_SCALE}
                                />
                            </div>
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
                                        className={`step-frame${stepIssues[idx] ? " has-issues" : ""}`}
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
