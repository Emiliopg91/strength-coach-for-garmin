import { AppContext } from "@/context/AppContext";
import { Fragment, JSX, useContext } from "react";
import PageContent from "../layout/PageContent";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ExerciseDetails, ActivityDetails } from "@/utils/backend/models";
import NoPageBreak from "../layout/NoPageBreak";
import { ActivityUtils } from "@/utils/ActivityUtils";

type Props = {
    activities: ActivityDetails[];
    exercises: ExerciseDetails[];
};

export default function ActivitiesSection({
    activities,
    exercises: exercises_details,
}: Props): JSX.Element {
    const {
        translate,
        formatTimeDate,
        formatDuration,
        fromKg,
        getWeightUnit,
        formatNumber,
    } = useContext(I18nSettingsContext);
    const { exerciseName } = useContext(AppContext);

    // Average intensity of the sets and performance of the exercises, as Home and the activity show
    // them, of some activities; one line each, without one when no set has it
    const percentageLines = (steps: ActivityDetails["steps"][]) => {
        const totals = ActivityUtils.percentageTotals(steps);
        const lines: [string, number | null][] = [
            [
                "intensity",
                ActivityUtils.average(
                    totals.intensitySum,
                    totals.intensitySets,
                ),
            ],
            [
                "performance",
                ActivityUtils.average(
                    totals.performanceSum,
                    totals.performanceExercises,
                ),
            ],
        ];
        return lines.map(
            ([key, value]) =>
                value !== null && (
                    <Fragment key={key}>
                        <br />
                        <b>{translate(key) + ": "}</b>
                        {formatNumber(value, 0)} %
                    </Fragment>
                ),
        );
    };
    const periodLines = percentageLines(activities.map((a) => a.steps));
    const hasPeriodLines = periodLines.some(Boolean);

    return (
        <PageContent>
            <h2>{translate("activities")}</h2>
            <div className="section-container">
                {hasPeriodLines && (
                    <div className="report-table">
                        <b>{translate("period_average")}</b>
                        {periodLines}
                    </div>
                )}
                {activities.map((activity) => {
                    const { exercises, groupedSeries } =
                        ActivityUtils.groupByExercises(activity.steps);
                    return (
                        <NoPageBreak key={activity.timestamp}>
                            <h4>
                                {activity.name +
                                    " @ " +
                                    formatTimeDate(activity.timestamp)}
                            </h4>
                            <div className="section-container">
                                <div className="report-table">
                                    <b>{translate("sport") + ": "}</b>
                                    {translate("sport_" + activity.sport) +
                                        " - " +
                                        translate(
                                            "subsport_" +
                                                activity.sport +
                                                "_" +
                                                activity.subSport,
                                        )}
                                    <br />
                                    <b>{translate("time") + ": "}</b>
                                    {ActivityUtils.times(
                                        activity,
                                        formatDuration,
                                    )}
                                    <br />
                                    <b>{translate("active_calories") + ": "}</b>
                                    {ActivityUtils.measured(
                                        activity.activeCalories,
                                        String,
                                    )}
                                    <br />
                                    <b>{translate("workout_load") + ": "}</b>
                                    {ActivityUtils.measured(
                                        activity.trainingLoad,
                                        (v) => formatNumber(v, 0),
                                    )}
                                    {percentageLines([activity.steps])}
                                </div>
                                <br />
                                <div className="report-table">
                                    <table>
                                        <thead>
                                            <tr>
                                                <th>{translate("exercise")}</th>
                                                <th className="num">
                                                    {translate("repetitions")}
                                                </th>
                                                <th className="num">
                                                    {translate("weight")}
                                                </th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {exercises.map((exercise) => {
                                                let name = exerciseName(
                                                    ...(exercise
                                                        .split("-")
                                                        .map(Number) as [
                                                        number,
                                                        number,
                                                    ]),
                                                );
                                                if (
                                                    exercises_details.find(
                                                        (e) =>
                                                            e.category +
                                                                "-" +
                                                                e.id ==
                                                            exercise,
                                                    )?.unilateral
                                                ) {
                                                    name =
                                                        name +
                                                        " (" +
                                                        translate(
                                                            "unilateral",
                                                        ) +
                                                        ")";
                                                }

                                                return (
                                                    <>
                                                        {groupedSeries[
                                                            exercise
                                                        ].map(
                                                            ([, set], idx) => (
                                                                <tr
                                                                    key={
                                                                        exercise
                                                                    }
                                                                >
                                                                    {idx ===
                                                                        0 && (
                                                                        <td
                                                                            rowSpan={
                                                                                groupedSeries[
                                                                                    exercise
                                                                                ]
                                                                                    .length
                                                                            }
                                                                        >
                                                                            {
                                                                                name
                                                                            }
                                                                        </td>
                                                                    )}
                                                                    <td className="num">
                                                                        {
                                                                            set.reps
                                                                        }
                                                                    </td>
                                                                    <td className="num">
                                                                        {formatNumber(
                                                                            fromKg(
                                                                                set.weight ??
                                                                                    0,
                                                                            ),
                                                                            1,
                                                                        ) +
                                                                            " " +
                                                                            getWeightUnit()}
                                                                    </td>
                                                                </tr>
                                                            ),
                                                        )}
                                                    </>
                                                );
                                            })}
                                        </tbody>
                                    </table>
                                </div>
                            </div>
                        </NoPageBreak>
                    );
                })}
            </div>
        </PageContent>
    );
}
