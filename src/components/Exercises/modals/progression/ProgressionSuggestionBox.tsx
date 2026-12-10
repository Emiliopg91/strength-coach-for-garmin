import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ProgressionSuggestion } from "@/utils/backend/models";
import { Button } from "@mui/material";
import { useContext } from "react";

type Props = {
    suggestion: ProgressionSuggestion;
    onApply: () => void;
    onDismiss: () => void;
};

/** Pending suggestion, raising the load or deloading after a stall, with the buttons to apply or dismiss it. */
export function ProgressionSuggestionBox({
    suggestion,
    onApply,
    onDismiss,
}: Props) {
    const { translate, fromKg, formatNumber, getWeightUnit } =
        useContext(I18nSettingsContext);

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
                                sx={{ ml: 1 }}
                            >
                                {translate("dismiss_suggestion")}
                            </Button>
                        </td>
                    </tr>
                </tbody>
            </table>
        </>
    );
}
