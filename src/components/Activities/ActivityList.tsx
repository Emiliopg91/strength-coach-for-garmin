import { AppContext } from "@/context/AppContext";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { useBackendList } from "@/hooks/useBackendList";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { BackendClient } from "@/utils/backend/client";
import { ActivityListItem } from "@/utils/backend/models";
import { useContext, useState } from "react";
import { ActivityModal } from "./modals/ActivityModal";
import { ActivityRow } from "./rows/ActivityRow";
import { BackendListener } from "@/utils/backend/listener";
import { ActivityFrontDetails, ActivityUtils } from "@/utils/ActivityUtils";
import "@/styles/Activities/ActivityList.css";
import { Button } from "@mui/material";
import { ActivitiesCompareModal } from "./modals/ActivitiesCompareModal";
import { useFilterList } from "@/hooks/useFilterList";
import { useBatchedRows } from "@/hooks/useBatchedRows";
import { ImportActivitiesMenu } from "./menus/ImportActivitiesMenu";
import { ActivitiesWeeklyChart } from "./charts/ActivitiesWeeklyChart";

interface ActivitiesListProps {
    /// Text the filter starts with
    initialFilter?: string;
}

export function ActivitiesList({ initialFilter }: ActivitiesListProps) {
    const { activitiesVersion } = useContext(AppContext);
    const withLoading = useLoadingTask();
    const { translate, fromKg, formatTimeDate } =
        useContext(I18nSettingsContext);
    const [activities, setActivities, refreshList] =
        useBackendList<ActivityListItem>(
            () => BackendClient.getActivities(null),
            [activitiesVersion],
        );
    const [activityDetails, setActivityDetails] = useState<
        ActivityFrontDetails | undefined
    >(undefined);
    const [selected, setSelected] = useState<number[]>([]);
    // A selected activity may have been deleted since
    const toCompare = selected.filter((date) =>
        activities.some((activity) => activity.timestamp == date),
    );
    // Only activities of the same name are compared
    const toCompareName = activities.find(
        (activity) => activity.timestamp == toCompare[0],
    )?.name;
    const [comparingActivities, setComparingActivities] = useState<
        [ActivityFrontDetails, ActivityFrontDetails] | undefined
    >(undefined);

    useBackendEvent(BackendListener.onActivityLocationUpdate, (data) => {
        setActivities((prev) => {
            return prev.map((item) => {
                if (item.timestamp !== data.activity) return item;
                return { ...item, name: data.location };
            });
        });
    });

    const getActivityDetails = (timestamp: number) => {
        withLoading(BackendClient.getActivityDetails(timestamp)).then(
            (details) => {
                setActivityDetails(
                    ActivityUtils.detailsFromBackend(details, fromKg),
                );
            },
        );
    };

    const toggleSelect = (activity: ActivityListItem) => {
        if (
            (activity.hasSets && toCompareName === undefined) ||
            toCompareName == activity.name
        ) {
            if (toCompare.includes(activity.timestamp)) {
                setSelected(
                    toCompare.filter((date) => date != activity.timestamp),
                );
            } else if (toCompare.length < 2) {
                setSelected([...toCompare, activity.timestamp]);
            }
        }
    };

    const goToCompare = () => {
        withLoading(
            BackendClient.getActivitiesToCompare(
                toCompare.toSorted((a, b) => a - b),
            ),
        ).then(([first, second]) => {
            setComparingActivities([
                ActivityUtils.detailsFromBackend(first, fromKg),
                ActivityUtils.detailsFromBackend(second, fromKg),
            ]);
        });
    };

    const [filter, filteredActivities, filtering] = useFilterList(
        activities,
        (activity) => {
            return [
                formatTimeDate(activity.timestamp),
                activity.name,
                translate("sport_" + activity.sport) +
                    " - " +
                    translate(
                        "subsport_" + activity.sport + "_" + activity.subSport,
                    ),
            ];
        },
        initialFilter,
    );
    const [visibleActivities, sentinel] = useBatchedRows(filteredActivities);

    return (
        <>
            <div className="list-header">
                {filter}
                <div className="list-actions">
                    {toCompare.length == 2 && (
                        <Button variant="outlined" onClick={goToCompare}>
                            {translate("compare")}
                        </Button>
                    )}
                    <ImportActivitiesMenu onImported={refreshList} />
                </div>
            </div>
            <div className="list-layer">
                {!filtering && (
                    <ActivitiesWeeklyChart activities={activities} />
                )}
                <table>
                    <thead>
                        <tr>
                            <th></th>
                            <th>{translate("date")}</th>
                            <th>{translate("sport")}</th>
                            <th>{translate("name")}</th>
                            <th className="num">{translate("time")}</th>
                            <th className="num">
                                {translate("active_calories")}
                            </th>
                            <th className="num">{translate("workout_load")}</th>
                        </tr>
                    </thead>

                    <tbody>
                        {visibleActivities.map((activity) => (
                            <ActivityRow
                                key={activity.timestamp}
                                activity={activity}
                                onSelect={getActivityDetails}
                                selectedForCompare={toCompare.includes(
                                    activity.timestamp,
                                )}
                                onToggleCompare={toggleSelect}
                            />
                        ))}
                        {sentinel}
                    </tbody>
                </table>
            </div>

            <div>
                {activityDetails && (
                    <ActivityModal
                        activity={activityDetails}
                        onClose={() => setActivityDetails(undefined)}
                        onUpdate={() => refreshList()}
                    />
                )}
            </div>

            {comparingActivities && (
                <ActivitiesCompareModal
                    activities={comparingActivities}
                    onClose={() => setComparingActivities(undefined)}
                />
            )}
        </>
    );
}
