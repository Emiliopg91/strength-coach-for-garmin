import {
    ExerciseDetails,
    ExerciseListItem,
    ProgressionSuggestion,
} from "@/utils/backend/models";
import { ExerciseModal } from "./modals/ExerciseModal";
import { ExerciseRow } from "./rows/ExerciseRow";
import { useContext, useState } from "react";
import { BackendClient } from "@/utils/backend/client";
import { AppContext } from "@/context/AppContext";
import { useBackendList } from "@/hooks/useBackendList";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useFilterList } from "@/hooks/useFilterList";
import { useBatchedRows } from "@/hooks/useBatchedRows";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import "@/styles/Exercises/ExercisesList.css";
import { ActivityUtils } from "@/utils/ActivityUtils";

/// Only exercises with a record or planned in some workout are listed; those outside every
/// enabled workout (`active`) are dimmed.
/// `bodyweight`: kg at the record's date, null when unknown or without record.
export type ExerciseListEntry = ExerciseListItem & {
    bodyweight: number | null;
};

export function ExercisesList() {
    const loadingTask = useLoadingTask();
    const {
        activitiesVersion,
        exerciseName,
        categoryName,
        setProgressionsAvailable,
        unsetProgressionsAvailable,
    } = useContext(AppContext);
    const { translate, formatDate } = useContext(I18nSettingsContext);
    const [exercises, setExercises] = useBackendList<ExerciseListEntry>(
        () =>
            Promise.all([
                BackendClient.getExercises(),
                BackendClient.getBodyComposition(),
            ]).then(([data, bodyComposition]) => {
                // Exercises in enabled workouts first, then the dimmed ones; within each, those
                // with a record before those without one yet, each group by name
                const group = (e: ExerciseListItem) =>
                    (e.active ? 0 : 2) + (e.used ? 0 : 1);
                const byName = (a: ExerciseListItem, b: ExerciseListItem) =>
                    group(a) - group(b) ||
                    exerciseName(a.category, a.id).localeCompare(
                        exerciseName(b.category, b.id),
                    );

                return data
                    .map((e) => ({
                        ...e,
                        bodyweight: e.used
                            ? ActivityUtils.bodyweightAt(
                                  bodyComposition,
                                  e.date,
                              )
                            : null,
                    }))
                    .toSorted(byName);
            }),
        [activitiesVersion],
    );
    const [exerciseDetails, setExerciseDetails] = useState<
        ExerciseDetails | undefined
    >(undefined);
    const [suggestion, setSuggestion] = useState<ProgressionSuggestion | null>(
        null,
    );

    const fetchExercise = (category: number, id: number) =>
        Promise.all([
            BackendClient.getExerciseDetails(category, id),
            BackendClient.getProgressionSuggestion(category, id),
        ]);

    const getExerciseDetails = (category: number, id: number) => {
        loadingTask(fetchExercise(category, id)).then(
            ([details, suggestion]) => {
                setExerciseDetails(details);
                setSuggestion(suggestion);
            },
        );
    };

    // From the background: without the overlay, and not to open it again if it was closed meanwhile
    const reloadExercise = ({ category, id }: ExerciseDetails) => {
        fetchExercise(category, id).then(([details, suggestion]) => {
            setExerciseDetails((shown) =>
                shown?.category === category && shown.id === id
                    ? details
                    : shown,
            );
            setSuggestion(suggestion);
        });
    };

    // The row reflects the suggestion pending, if any, and whether it is a deload
    const setPendingProgression = (
        exercise: ExerciseDetails,
        pending: ProgressionSuggestion | null,
    ) => {
        setExercises((prevs) => {
            const newItems = prevs.map((cur) =>
                cur.category == exercise.category && cur.id == exercise.id
                    ? {
                          ...cur,
                          progression: pending != null,
                          stall: pending?.stall ?? false,
                      }
                    : cur,
            );

            if (newItems.find((e) => e.progression)) {
                setProgressionsAvailable();
            } else {
                unsetProgressionsAvailable();
            }

            return newItems;
        });
    };

    const [filter, filteredExercises] = useFilterList(exercises, (exercise) => {
        return [
            exerciseName(exercise.category, exercise.id),
            categoryName(exercise.category),
            formatDate(exercise.date),
        ];
    });

    const [visibleExercises, sentinel] = useBatchedRows(filteredExercises);

    return (
        <>
            <div className="list-header">{filter}</div>
            <div className="list-layer">
                <table>
                    <colgroup>
                        <col />
                        <col className="col-140" />
                        <col className="col-120" />
                        <col className="col-120" />
                        <col className="col-100" />
                    </colgroup>
                    <thead>
                        <tr>
                            <th>{translate("exercise")}</th>
                            <th className="num">{translate("pr")}</th>
                            <th className="num">{translate("date")}</th>
                            <th className="num">{translate("rm")}</th>
                            <th className="num">{translate("relative_rm")}</th>
                        </tr>
                    </thead>
                    <tbody>
                        {visibleExercises.map((exercise) => (
                            <ExerciseRow
                                key={`${exercise.category}_${exercise.id}`}
                                exercise={exercise}
                                onSelect={getExerciseDetails}
                            />
                        ))}
                        {sentinel}
                    </tbody>
                </table>
            </div>

            <div>
                {exerciseDetails && (
                    <ExerciseModal
                        exercise={exerciseDetails}
                        suggestion={suggestion}
                        onProgressionApplied={() => {
                            setPendingProgression(exerciseDetails, null);
                        }}
                        onSuggestionChange={(sug) =>
                            setPendingProgression(exerciseDetails, sug)
                        }
                        onClose={() => setExerciseDetails(undefined)}
                        onReload={() => reloadExercise(exerciseDetails)}
                    />
                )}
            </div>
        </>
    );
}
