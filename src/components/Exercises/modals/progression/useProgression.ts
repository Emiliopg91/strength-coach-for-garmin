import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { BackendListener } from "@/utils/backend/listener";
import { ExerciseDetails, ProgressionSuggestion } from "@/utils/backend/models";
import { useContext, useEffect, useEffectEvent, useRef, useState } from "react";

/**
 * Progression of an exercise: whether it is on, its parameters (reps range and weight increment)
 * being edited, the current status and the pending suggestion, refetched as the settings change.
 */
export function useProgression(
    exercise: ExerciseDetails,
    unilateral: boolean,
    suggestionInput: ProgressionSuggestion | null,
    onSuggestionChange: (sug: ProgressionSuggestion | null) => void,
    onProgressionApplied: () => void,
) {
    const { fromKg, toKg } = useContext(I18nSettingsContext);
    const { reloadUnloadableWorkouts } = useContext(AppContext);

    const [progression, setProgression] = useState(exercise.progression);
    const [suggestion, setSuggestion] = useState<ProgressionSuggestion | null>(
        suggestionInput,
    );
    const [progressionStatus, setProgressionStatus] =
        useState<ProgressionSuggestion | null>(null);
    const [range, setRange] = useState(exercise.repsRange);
    // Value being edited as "N-N-...-N"; the range above only changes once saved
    const [rangeInput, setRangeInput] = useState(exercise.repsRange);
    const [weightInput, setWeightInput] = useState(fromKg(exercise.progWeight));
    const [weigh, setWeight] = useState(fromKg(exercise.progWeight));
    // Reset to the new prop during render instead of in an effect
    const [prevExercise, setPrevExercise] = useState(exercise);
    if (prevExercise !== exercise) {
        setPrevExercise(exercise);
        setProgression(exercise.progression);
        setSuggestion(suggestionInput);
        setRange(exercise.repsRange);
        setRangeInput(exercise.repsRange);
        setWeightInput(fromKg(exercise.progWeight));
        setWeight(fromKg(exercise.progWeight));
    }
    const parsedRange = (() => {
        if (!/^\d+(-\d+)+$/.test(rangeInput)) {
            return null;
        }
        const steps = rangeInput.split("-").map((s) => parseInt(s));
        const valid =
            steps[0] > 0 && steps.every((s, i) => i == 0 || s > steps[i - 1]);
        return valid ? steps : null;
    })();
    const parametersChanged =
        parsedRange != null &&
        (parsedRange.join("-") !== range || weightInput !== weigh);
    const loadingTask = useLoadingTask();

    // Effect events, so the parent's callback identity never retriggers the effect below
    const reportSuggestion = useEffectEvent(
        (sug: ProgressionSuggestion | null) => {
            setSuggestion(sug);
            onSuggestionChange(sug);
        },
    );

    const fetchSuggestion = useEffectEvent(() => {
        loadingTask(
            BackendClient.getProgressionSuggestion(
                exercise.category,
                exercise.id,
            ),
        ).then(reportSuggestion);
    });

    const reportProgressionStatus = useEffectEvent(
        (sug: ProgressionSuggestion | null) => {
            setProgressionStatus(sug);
        },
    );

    const fetchProgressionStatus = useEffectEvent(() => {
        loadingTask(
            BackendClient.getProgressionStatus(exercise.category, exercise.id),
        ).then(reportProgressionStatus);
    });

    // The status depends on the workouts too, which the assistant may change
    useBackendEvent<void>(BackendListener.onDataChanged, () => {
        BackendClient.getProgressionStatus(exercise.category, exercise.id).then(
            setProgressionStatus,
        );
    });

    const settingsKey = `${exercise.category}|${exercise.id}|${progression}|${unilateral}|${range}|${weigh}`;
    // Settings the current suggestion was fetched for; the initial one comes from the parent
    const fetchedFor = useRef<string | null>(settingsKey);

    // Debounced so a burst of setting changes only fetches once
    useEffect(() => {
        fetchProgressionStatus();

        if (!progression) {
            if (fetchedFor.current !== null) {
                fetchedFor.current = null;
                reportSuggestion(null);
            }
            return;
        }
        if (fetchedFor.current === settingsKey) {
            return;
        }

        const timer = setTimeout(() => {
            fetchedFor.current = settingsKey;
            fetchSuggestion();
        }, 200);
        return () => clearTimeout(timer);
    }, [settingsKey, progression]);

    const applySuggestion = () => {
        loadingTask(
            BackendClient.applyProgressionSuggestion(
                exercise.category,
                exercise.id,
                suggestion!,
            ),
        )
            .then(() => {
                setSuggestion(null);
                onProgressionApplied();
                reloadUnloadableWorkouts();
                // Applying only raises lower steps, or lowers heavier ones on a deload, so the
                // resulting status may differ from the suggestion
                return loadingTask(
                    BackendClient.getProgressionStatus(
                        exercise.category,
                        exercise.id,
                    ),
                );
            })
            .then(setProgressionStatus);
    };

    /**
     * Sets the current progression to `weight` (in the display unit) x `reps` (of each side for a
     * unilateral exercise), updating the workouts, then refetches the status and the suggestion.
     */
    const setStatus = (weight: number, reps: number) =>
        loadingTask(
            BackendClient.setProgressionStatus(
                exercise.category,
                exercise.id,
                toKg(weight),
                unilateral ? reps * 2 : reps,
            ),
        )
            .then(() => {
                onProgressionApplied();
                reloadUnloadableWorkouts();
                return loadingTask(
                    Promise.all([
                        BackendClient.getProgressionStatus(
                            exercise.category,
                            exercise.id,
                        ),
                        BackendClient.getProgressionSuggestion(
                            exercise.category,
                            exercise.id,
                        ),
                    ]),
                );
            })
            .then(([status, sug]) => {
                setProgressionStatus(status);
                setSuggestion(sug);
                onSuggestionChange(sug);
            });

    const dismissSuggestion = () => {
        loadingTask(
            BackendClient.dismissProgressionSuggestion(
                exercise.category,
                exercise.id,
            ),
        ).then(() => {
            setSuggestion(null);
            onProgressionApplied();
        });
    };

    const toggleProgression = () => {
        loadingTask(
            BackendClient.setExerciseProgression(
                exercise.category,
                exercise.id,
                !progression,
            ),
        ).then(() => {
            setProgression((prev) => !prev);
        });
    };

    // Keystrokes that break the "N-N-...-N" pattern are dropped
    const onRangeChange = (e: React.ChangeEvent<HTMLInputElement>) => {
        const value = e.target.value;
        if (/^\d{0,3}(-\d{0,3})*$/.test(value)) {
            setRangeInput(value);
        }
    };

    const updateProgressionParameters = () => {
        if (!parsedRange) {
            return;
        }
        const normalized = parsedRange.join("-");

        setRangeInput(normalized);

        loadingTask(
            BackendClient.setExerciseProgressionParameters(
                exercise.category,
                exercise.id,
                normalized,
                toKg(weightInput),
            ),
        ).then(() => {
            setRange(normalized);
            setWeight(weightInput);
            // Percentage loads are rounded to the increment
            reloadUnloadableWorkouts();
        });
    };

    return {
        progression,
        suggestion,
        progressionStatus,
        rangeInput,
        weightInput,
        setWeightInput,
        parsedRange,
        parametersChanged,
        /** Whether the parameters have something typed, valid or not, and not saved */
        edited: rangeInput !== range || weightInput !== weigh,
        toggleProgression,
        applySuggestion,
        dismissSuggestion,
        setStatus,
        onRangeChange,
        updateProgressionParameters,
    };
}

export type Progression = ReturnType<typeof useProgression>;
