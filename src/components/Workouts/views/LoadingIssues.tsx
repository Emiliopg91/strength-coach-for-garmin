import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { LoadingIssue, LoadingIssueKind } from "@/utils/backend/models";
import { Alert } from "@mui/material";
import { useContext } from "react";
import "@/styles/Workouts/LoadingIssues.css";

type Props = {
    issues: LoadingIssue[];
    /** Workout they are in, where it isn't the one shown */
    workout?: string;
};

/** What can't be loaded with the gym equipment, with the closest weights that can. */
export function LoadingIssues({ issues, workout }: Props) {
    const { exerciseName } = useContext(AppContext);
    const { translate, fromKg, formatNumber, getWeightUnit } =
        useContext(I18nSettingsContext);

    if (issues.length == 0) {
        return null;
    }

    const formatWeight = (kg: number) =>
        `${formatNumber(fromKg(kg), 1)} ${getWeightUnit()}`;

    const issueText = (issue: LoadingIssue) => {
        const names = issue.exercises
            .map((e) => exerciseName(e.exCat, e.exId))
            .join(" + ");
        if (issue.kind != LoadingIssueKind.Weight || issue.weight == null) {
            return translate(
                issue.kind == LoadingIssueKind.Bars
                    ? "loading_issue_bars"
                    : "loading_issue_plates",
                [names],
            );
        }

        const weight = formatWeight(issue.weight);
        const problem =
            issue.dumbbells != null && issue.dumbbells > 1
                ? translate("loading_issue_weight_dumbbells", [
                      names,
                      weight,
                      issue.dumbbells.toString(),
                  ])
                : translate("loading_issue_weight", [names, weight]);
        if (issue.nearest.length == 0) {
            return problem;
        }
        const nearest = translate(
            issue.nearest.length > 1
                ? "loading_issue_nearest_two"
                : "loading_issue_nearest",
            issue.nearest.map(formatWeight),
        );
        return `${problem}. ${nearest}`;
    };

    return (
        <Alert severity="warning" className="loading-issues">
            {workout && <b>{workout}</b>}
            {issues.map((issue, idx) => (
                <div key={idx}>{issueText(issue)}</div>
            ))}
        </Alert>
    );
}
