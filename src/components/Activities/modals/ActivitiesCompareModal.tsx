import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { Fragment, useContext } from "react";
import { ActivityFrontDetails, ActivityUtils } from "@/utils/ActivityUtils";
import { ActivityStepDto } from "@/utils/backend/models";
import { Modal } from "@/components/Dialogs/Modal";
import "@/styles/Activities/ActivityModal.css";

type Props = {
    activities: ActivityFrontDetails[];
    onClose: () => void;
};

export function ActivitiesCompareModal({ activities, onClose }: Props) {
    const {
        translate,
        fromKg,
        getWeightUnit,
        formatDuration,
        formatTimeDate,
        formatNumber,
    } = useContext(I18nSettingsContext);
    const { exerciseName } = useContext(AppContext);
    // "<value> - <label>" for a value of the RPE or feeling scales, empty when unset
    const scaleText = (scale: "rpe" | "feeling", value: number | null) =>
        value == null ? "" : value + " - " + translate(scale + "_" + value);
    // Sets with exercise grouped by exercise ("cat-id"); exercises follow the order
    // of their first set across activities
    const exercises: string[] = [];
    const groupedSets = activities.map((s) => {
        const groups: Record<string, ActivityStepDto[]> = {};
        s.steps
            .filter((step) => step.exCat != null)
            .sort((a, b) => a.idx - b.idx)
            .forEach((step) => {
                const key = step.exCat + "-" + step.exId;
                if (!groups[key]) {
                    groups[key] = [];
                }
                groups[key].push(step);
            });
        return groups;
    });

    let pos = 0;
    while (true) {
        let any = false;
        for (const groups of groupedSets) {
            const keys = Object.keys(groups);
            if (keys.length > pos) {
                if (!exercises.includes(keys[pos])) {
                    exercises.push(keys[pos]);
                }
                any = true;
            }
        }
        if (!any) break;
        pos++;
    }

    const formatWhole = (value: number) => formatNumber(value, 0);

    return (
        <Modal
            onClose={onClose}
            header={
                <span>
                    {translate("activities_comparison") +
                        ": " +
                        activities[0].name}
                </span>
            }
            body={
                <table id="activities-compare-table">
                    <colgroup>
                        <col className="col-230" />
                        <col className="col-180" />
                        <col className="col-180" />
                    </colgroup>

                    <tbody>
                        <tr>
                            <td className="divider-bottom-white"></td>
                            <td className="divider-bottom-white">
                                <b>{formatTimeDate(activities[0].timestamp)}</b>
                            </td>
                            <td className="divider-bottom-white">
                                <b>{formatTimeDate(activities[1].timestamp)}</b>
                            </td>
                        </tr>
                        <tr>
                            <td>{translate("time")}</td>
                            <td>
                                {ActivityUtils.times(
                                    activities[0],
                                    formatDuration,
                                )}
                            </td>
                            <td>
                                {ActivityUtils.times(
                                    activities[1],
                                    formatDuration,
                                )}
                            </td>
                        </tr>
                        <tr>
                            <td>{translate("calories")}</td>
                            <td>
                                {ActivityUtils.measured(
                                    activities[0].activeCalories,
                                    (v) => `${formatWhole(v)} kcal`,
                                )}
                            </td>
                            <td>
                                {ActivityUtils.measured(
                                    activities[1].activeCalories,
                                    (v) => `${formatWhole(v)} kcal`,
                                )}
                            </td>
                        </tr>
                        <tr>
                            <td>{translate("volume")}</td>
                            <td>
                                {formatNumber(fromKg(activities[0].volume), 0)}{" "}
                                {getWeightUnit()}
                            </td>
                            <td>
                                {formatNumber(fromKg(activities[1].volume), 0)}{" "}
                                {getWeightUnit()}
                            </td>
                        </tr>
                        <tr>
                            <td>{translate("workout_load")}</td>
                            <td>
                                {ActivityUtils.measured(
                                    activities[0].trainingLoad,
                                    formatWhole,
                                )}
                            </td>
                            <td>
                                {ActivityUtils.measured(
                                    activities[1].trainingLoad,
                                    formatWhole,
                                )}
                            </td>
                        </tr>
                        <tr>
                            <td>{translate("rpe")}</td>
                            <td>{scaleText("rpe", activities[0].rpe)}</td>
                            <td>{scaleText("rpe", activities[1].rpe)}</td>
                        </tr>
                        <tr>
                            <td>{translate("feeling")}</td>
                            <td>
                                {scaleText("feeling", activities[0].feeling)}
                            </td>
                            <td>
                                {scaleText("feeling", activities[1].feeling)}
                            </td>
                        </tr>
                        <tr className="activities-compare-heading">
                            <td className="divider-bottom-white">
                                <br />
                                {translate("exercise")}
                            </td>
                            <td className="divider-bottom-white" colSpan={2}>
                                <br />
                                {translate("series")}
                            </td>
                        </tr>
                        {exercises.map((exercise) => (
                            <tr key={`exercise-${exercise}`}>
                                <td className="divider-bottom-white">
                                    {exerciseName(
                                        ...(exercise.split("-").map(Number) as [
                                            number,
                                            number,
                                        ]),
                                    )}
                                </td>
                                {groupedSets.map((groups, idx) => (
                                    <td
                                        key={`activity-${idx}`}
                                        className="divider-bottom-white"
                                    >
                                        {groups[exercise]?.map((set) => (
                                            <Fragment
                                                key={`activity-${idx}-set-${set.idx}`}
                                            >
                                                {set.reps +
                                                    " x " +
                                                    formatNumber(
                                                        set.weight ?? 0,
                                                        1,
                                                        0,
                                                    ) +
                                                    " " +
                                                    getWeightUnit()}
                                                <br />
                                            </Fragment>
                                        ))}
                                    </td>
                                ))}
                            </tr>
                        ))}
                    </tbody>
                </table>
            }
        />
    );
}
