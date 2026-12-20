import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { LoadingIssues } from "@/components/Workouts/views/LoadingIssues";
import { BackendClient } from "@/utils/backend/client";
import {
    ProgressionSuggestion,
    WorkoutLoadingIssues,
} from "@/utils/backend/models";
import { Button } from "@mui/material";
import { useContext, useEffect, useState } from "react";
import "@/styles/Exercises/ExerciseModal.css";

type Props = {
    category: number;
    id: number;
    suggestion: ProgressionSuggestion;
    onApply: () => void;
    onDismiss: () => void;
};

/**
 * Pending suggestion, raising the load or deloading after a stall, with the buttons to apply or dismiss
 * it and the workouts where it couldn't be loaded.
 */
export function ProgressionSuggestionBox({
    category,
    id,
    suggestion,
    onApply,
    onDismiss,
}: Props) {
    const { translate, fromKg, formatNumber, getWeightUnit } =
        useContext(I18nSettingsContext);
    const [issues, setIssues] = useState<WorkoutLoadingIssues[]>([]);

    useEffect(() => {
        let current = true;
        BackendClient.getSuggestionLoadingIssues(category, id, suggestion)
            .then((found) => {
                if (current) {
                    setIssues(found);
                }
            })
            .catch(() => console.warn("Could not check the equipment"));
        return () => {
            current = false;
        };
    }, [category, id, suggestion]);

    return (
        <>
            <hr />
            <table className="full-width">
                <tbody>
                    <tr>
                        <td>
                            <>
                                {translate(
                                    suggestion.stall
                                        ? "exercises_requires_deload"
                                        : "exercises_requires_progression",
                                    [
                                        suggestion.reps.toString(),
                                        formatNumber(
                                            fromKg(suggestion.weight),
                                            1,
                                        ),
                                        getWeightUnit(),
                                    ],
                                )}
                            </>
                        </td>
                        <td>
                            <Button variant="contained" onClick={onApply}>
                                {translate("apply_suggestion")}
                            </Button>
                            <Button
                                variant="contained"
                                color="error"
                                onClick={onDismiss}
                                className="dismiss-suggestion"
                            >
                                {translate("dismiss_suggestion")}
                            </Button>
                        </td>
                    </tr>
                </tbody>
            </table>
            {issues.map(({ workout, issues }) => (
                <LoadingIssues
                    key={workout}
                    workout={workout}
                    issues={issues}
                />
            ))}
        </>
    );
}
