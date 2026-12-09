import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { WorkoutLoad } from "@/utils/ActivityUtils";
import { MuscleSets } from "@/utils/backend/models";
import { useContext } from "react";
import { Heatmap } from "../charts/Heatmap";
import { MuscleMap } from "../charts/MuscleMap";
import { WorkloadChart } from "../charts/WorkloadChart";
import { HomeStats, PERIODS } from "../useHomeData";

type Props = {
    workload: WorkoutLoad[];
    heatMapData: [number, number][][] | undefined;
    stats: HomeStats;
    muscleSets: Record<string, MuscleSets>;
};

/** Workload chart, heatmap, totals of today and the last two weeks, and the muscle map. */
export function TrainingStatusCard({
    workload,
    heatMapData,
    stats,
    muscleSets,
}: Props) {
    const { translate, formatDuration, formatNumber } =
        useContext(I18nSettingsContext);

    return (
        <div className="dashboard-box">
            <fieldset>
                <legend>{translate("training_status")}</legend>
                <div className="training-status-charts">
                    <div>
                        {workload.length > 0 && (
                            <WorkloadChart
                                workload={workload}
                                minDate={workload[0].date}
                            />
                        )}
                    </div>
                    <Heatmap data={heatMapData} />
                </div>
                <div className="training-status-summary">
                    <table id="last-days">
                        <colgroup>
                            <col />
                            <col />
                            <col />
                            <col />
                        </colgroup>
                        <thead>
                            <tr>
                                <th></th>
                                <th>{translate("today")}</th>
                                <th>{translate("this_week")}</th>
                                <th>{translate("previous_week")}</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr>
                                <td>{translate("activities")}</td>
                                {PERIODS.map((p) => (
                                    <td key={p}>
                                        {formatNumber(stats[p].activities, 0)}
                                    </td>
                                ))}
                            </tr>
                        </tbody>
                        <tbody>
                            <tr>
                                <td>{translate("workout_load")}</td>
                                {PERIODS.map((p) => (
                                    <td key={p}>
                                        {formatNumber(
                                            stats[p].activities > 0
                                                ? stats[p].load /
                                                      stats[p].activities
                                                : 0,
                                            0,
                                        ) +
                                            " / " +
                                            formatNumber(stats[p].load, 0)}
                                    </td>
                                ))}
                            </tr>
                        </tbody>
                        <tbody>
                            <tr>
                                <td>{translate("active_time")}</td>
                                {PERIODS.map((p) => (
                                    <td key={p}>
                                        {formatDuration(stats[p].time)}
                                    </td>
                                ))}
                            </tr>
                        </tbody>
                        <tbody>
                            <tr>
                                <td>{translate("active_calories")}</td>
                                {PERIODS.map((p) => (
                                    <td key={p}>
                                        {formatNumber(stats[p].kcal, 0)} Kcal
                                    </td>
                                ))}
                            </tr>
                        </tbody>
                    </table>
                    <MuscleMap data={muscleSets} />
                </div>
            </fieldset>
        </div>
    );
}
