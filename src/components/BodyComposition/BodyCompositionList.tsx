import { BackendClient } from "@/utils/backend/client";
import { Fragment, useContext, useState } from "react";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { useBackendList } from "@/hooks/useBackendList";
import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BodyCompositionUtils } from "@/utils/BodyCompositionUtils";
import { BackendListener } from "@/utils/backend/listener";
import { BodyCompositionItem } from "@/utils/backend/models";
import { BodyCompositionDetailsModal } from "./modals/BodyCompositionDetailsModal";
import { Button } from "@mui/material";
import { BodyCompositionAddModal } from "./modals/BodyCompositionAddModal";
import { BodyCompositionChart } from "./charts/BodyCompositionChart";
import { BodyCompositionRow } from "./rows/BodyCompositionRow";
import { BodyCompositionCompareModal } from "./modals/BodyCompositionCompareModal";
import { AddBodyCompositionMenu } from "./menus/AddBodyCompositionMenu";
import "@/styles/BodyComposition/BodyComposition.css";

export function BodyCompositionList() {
    const { translate, formatNumber, settings } =
        useContext(I18nSettingsContext);
    const { user, activitiesVersion } = useContext(AppContext);

    const [bodyComposition, , refreshList, , refreshQuietly] = useBackendList(
        BackendClient.getBodyComposition,
        [],
    );
    useBackendEvent<void>(
        BackendListener.onBodyCompositionAdded,
        refreshQuietly,
    );
    // The assistant may have added or deleted some
    useBackendEvent<void>(BackendListener.onDataChanged, refreshQuietly);
    const showFfmi = bodyComposition.some(
        ({ weight, fatRatio }) =>
            BodyCompositionUtils.ffmi(weight, fatRatio, user.height) !=
            undefined,
    );
    // The list comes newest first
    const latest = bodyComposition.at(0);
    const bmr =
        latest &&
        BodyCompositionUtils.bmr(
            latest.weight,
            latest.fatRatio,
            latest.date,
            user,
        );
    // A single value, or none until loaded
    const [trainingCalories] = useBackendList(
        () =>
            BackendClient.getActivities(null).then((activities) => [
                BodyCompositionUtils.dailyTrainingCalories(
                    activities,
                    Date.now(),
                ),
            ]),
        [activitiesVersion],
    );
    const caloriesOf = (bmr: number): [string, number][] => {
        const maintenance = BodyCompositionUtils.maintenance(
            bmr,
            user.dailyActivity,
            trainingCalories.at(0) ?? 0,
        );
        const values: [string, number][] = [
            ["basal_metabolic_rate", bmr],
            ["maintenance_calories", maintenance],
        ];
        const weeklyKg = BodyCompositionUtils.weeklyChangeKg(
            user.weightGoal,
            settings.weightUnit,
        );
        if (weeklyKg != 0) {
            values.push([
                "target_calories",
                BodyCompositionUtils.target(bmr, maintenance, weeklyKg),
            ]);
        }
        return values;
    };
    const calories = bmr == undefined ? undefined : caloriesOf(bmr);
    const [addingNew, setAddingNew] = useState(false);
    const [details, setDetails] = useState<BodyCompositionItem | undefined>(
        undefined,
    );

    const [selected, setSelected] = useState<number[]>([]);
    // A selected entry may have been deleted since
    const toCompare = selected.filter((date) =>
        bodyComposition.some((entry) => entry.date == date),
    );
    const [comparingActivities, setComparingActivities] = useState<
        BodyCompositionItem[]
    >([]);

    const goToCompare = () => {
        const sorted = toCompare.toSorted((a, b) => a - b);
        const activities = sorted.map((date) =>
            bodyComposition.find((entry) => entry.date == date)!,
        );
        setComparingActivities(activities);
    };

    const toggleSelect = (metric: BodyCompositionItem) => {
        if (toCompare.includes(metric.date)) {
            setSelected(toCompare.filter((date) => date != metric.date));
        } else {
            if (toCompare.length < 3) {
                setSelected([...toCompare, metric.date]);
            }
        }
    };

    const openModal = (details: BodyCompositionItem) => {
        setDetails(details);
    };

    return (
        <>
            <div className="list-layer">
                {calories && (
                    <p className="text-center daily-calories">
                        {calories.map(([key, kcal], idx) => (
                            <Fragment key={key}>
                                {idx > 0 && " · "}
                                {translate(key)}:{" "}
                                <strong>{formatNumber(kcal, 0)} kcal</strong>
                            </Fragment>
                        ))}
                    </p>
                )}

                {bodyComposition.length > 1 && (
                    <BodyCompositionChart metrics={bodyComposition} />
                )}

                <table>
                    <thead>
                        <tr>
                            <th>{translate("date")}</th>
                            <th className="num">{translate("weight")}</th>
                            <th className="num">{translate("fat_ratio")}</th>
                            <th className="num">{translate("fat_mass")}</th>
                            <th className="num">{translate("muscle_mass")}</th>
                            <th className="num">{translate("water_ratio")}</th>
                            <th className="num">{translate("water_mass")}</th>
                            {showFfmi && (
                                <th className="num">{translate("ffmi")}</th>
                            )}
                        </tr>
                    </thead>
                    <tbody>
                        {bodyComposition.map((entry, idx) => (
                            <BodyCompositionRow
                                key={idx}
                                entry={entry}
                                showFfmi={showFfmi}
                                selectedForCompare={toCompare.includes(
                                    entry.date,
                                )}
                                onSelect={openModal}
                                onToggleCompare={toggleSelect}
                            />
                        ))}
                    </tbody>
                </table>
            </div>

            <div>
                {details && (
                    <BodyCompositionDetailsModal
                        entry={details}
                        onClose={() => {
                            setDetails(undefined);
                        }}
                        onDelete={refreshList}
                    />
                )}
                {addingNew && (
                    <BodyCompositionAddModal
                        onClose={() => {
                            setAddingNew(false);
                            refreshList();
                        }}
                        latest={
                            bodyComposition.length > 0
                                ? bodyComposition[0]
                                : undefined
                        }
                    />
                )}
                {comparingActivities.length >= 2 && (
                    <BodyCompositionCompareModal
                        entries={comparingActivities}
                        onClose={() => setComparingActivities([])}
                    />
                )}
            </div>
            <div className="list-action-bar list-action-bar-row">
                {toCompare.length >= 2 && (
                    <Button
                        variant="contained"
                        className="full-width-button mr-5"
                        onClick={goToCompare}
                    >
                        {translate("compare")}
                    </Button>
                )}
                <AddBodyCompositionMenu
                    onAddManually={() => {
                        setAddingNew(true);
                    }}
                    onImported={refreshList}
                />
            </div>
        </>
    );
}
