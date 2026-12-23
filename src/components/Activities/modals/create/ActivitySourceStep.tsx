import { useContext, useEffect, useEffectEvent, useState } from "react";
import {
    Autocomplete,
    Button,
    FormControlLabel,
    Radio,
    RadioGroup,
    TextField,
} from "@mui/material";
import { isToday } from "date-fns";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import {
    ActivityDraft,
    ActivityListItem,
    WorkoutListItem,
} from "@/utils/backend/models";
import { ActivityUtils } from "@/utils/ActivityUtils";
import { NewActivityForm, NewActivityUtils } from "@/utils/NewActivityUtils";

type Source = "workout" | "activity" | "scratch";

type Props = {
    onReady: (form: NewActivityForm) => void;
};

/** Choice of what the new activity starts from: a workout, a previous activity or nothing. */
export function ActivitySourceStep({ onReady }: Props) {
    const { translate, fromKg, formatDate } = useContext(I18nSettingsContext);
    const withLoading = useLoadingTask();
    const [source, setSource] = useState<Source>("workout");
    const [workouts, setWorkouts] = useState<WorkoutListItem[]>([]);
    const [activities, setActivities] = useState<ActivityListItem[]>([]);
    const [workout, setWorkout] = useState<WorkoutListItem | null>(null);
    const [activity, setActivity] = useState<ActivityListItem | null>(null);

    const load = useEffectEvent(() => {
        withLoading(
            Promise.all([
                BackendClient.getWorkoutList(),
                BackendClient.getPlannedWorkouts(),
                BackendClient.getActivities(null),
            ]),
        ).then(([allWorkouts, plans, allActivities]) => {
            const available = allWorkouts
                .filter((w) => w.enabled && w.hasSteps)
                .sort((a, b) => a.name.localeCompare(b.name));
            const strength = allActivities.filter(
                (a) => a.hasSets && ActivityUtils.isStrength(a),
            );
            const planned = plans.find(
                (p) =>
                    p.activity == null &&
                    isToday(p.date * 1000) &&
                    available.some((w) => w.id == p.workout),
            );
            setWorkouts(available);
            setActivities(strength);
            setWorkout(available.find((w) => w.id == planned?.workout) ?? null);
            setActivity(strength.at(0) ?? null);
            if (available.length == 0) {
                setSource(strength.length > 0 ? "activity" : "scratch");
            }
        });
    });

    useEffect(() => load(), []);

    const start = (draft: ActivityDraft | null, seconds: number) =>
        onReady(NewActivityUtils.form(draft, seconds, new Date(), fromKg));

    const onContinue = () => {
        if (source == "scratch") {
            start(null, 0);
        } else if (source == "workout" && workout) {
            withLoading(BackendClient.getWorkoutDraft(workout.id)).then(
                (draft) => start(draft, workout.avgTime),
            );
        } else if (source == "activity" && activity) {
            withLoading(
                BackendClient.getActivityDraft(activity.timestamp),
            ).then((draft) => start(draft, activity.timerTime));
        }
    };

    const ready =
        source == "scratch" ||
        (source == "workout" ? workout !== null : activity !== null);

    return (
        <>
            <RadioGroup
                value={source}
                onChange={(e) => setSource(e.target.value as Source)}
            >
                <FormControlLabel
                    value="workout"
                    disabled={workouts.length == 0}
                    control={<Radio size="small" />}
                    label={translate("new_activity_from_workout")}
                />
                <FormControlLabel
                    value="activity"
                    disabled={activities.length == 0}
                    control={<Radio size="small" />}
                    label={translate("new_activity_from_activity")}
                />
                <FormControlLabel
                    value="scratch"
                    control={<Radio size="small" />}
                    label={translate("new_activity_from_scratch")}
                />
            </RadioGroup>
            {source == "workout" && (
                <Autocomplete
                    key="workout"
                    size="small"
                    className="new-activity-source"
                    options={workouts}
                    value={workout}
                    getOptionKey={(w) => w.id}
                    getOptionLabel={(w) => w.name}
                    isOptionEqualToValue={(a, b) => a.id == b.id}
                    onChange={(_, w) => setWorkout(w)}
                    renderInput={(params) => (
                        <TextField {...params} label={translate("workout")} />
                    )}
                />
            )}
            {source == "activity" && (
                <Autocomplete
                    key="activity"
                    size="small"
                    className="new-activity-source"
                    options={activities}
                    value={activity}
                    getOptionKey={(a) => a.timestamp}
                    getOptionLabel={(a) =>
                        `${formatDate(a.timestamp)} · ${a.name}`
                    }
                    isOptionEqualToValue={(a, b) => a.timestamp == b.timestamp}
                    onChange={(_, a) => setActivity(a)}
                    renderInput={(params) => (
                        <TextField {...params} label={translate("activity")} />
                    )}
                />
            )}
            <hr />
            <Button
                variant="contained"
                className="full-width-button"
                disabled={!ready}
                onClick={onContinue}
            >
                {translate("continue")}
            </Button>
        </>
    );
}
