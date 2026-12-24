import { useContext, useMemo, useRef, useState } from "react";
import { Button, IconButton, Tooltip } from "@mui/material";
import { DateCalendar } from "@mui/x-date-pickers/DateCalendar";
import DeleteIcon from "@mui/icons-material/Delete";
import DownloadIcon from "@mui/icons-material/Download";
import EventIcon from "@mui/icons-material/Event";
import EventRepeatIcon from "@mui/icons-material/EventRepeat";
import { addMonths, format } from "date-fns";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useCurrentDay } from "@/hooks/useCurrentDay";
import { WorkoutListItem, WorkoutPlanListItem } from "@/utils/backend/models";
import "@/styles/Workouts/Planning.css";

// Local calendar day key, independent of the time of day
const dayKey = (date: Date) => format(date, "yyyy-MM-dd");

// Minimum time between two month changes, so a trackpad's burst of wheel events moves one month
const WHEEL_MONTH_THROTTLE_MS = 250;

// MUI's month header and its arrows are left out: a smaller title replaces it and the month
// changes with the mouse wheel
const NoCalendarHeader = () => null;

// A plan is done once an activity of its workout was imported on its day
const isDone = (plan: WorkoutPlanListItem) => plan.activity != null;

type Props = {
    plans: WorkoutPlanListItem[];
    /** Workouts, by id. */
    workouts: Map<number, WorkoutListItem>;
    /** Selected days, sorted and never empty; several only when none of them is past. */
    selectedDays: Date[];
    onSelectDays: (days: Date[]) => void;
    onRemove: (plan: WorkoutPlanListItem) => void;
    /** Opens the day picker to move a plan not done yet. */
    onReschedule: (plan: WorkoutPlanListItem) => void;
    /** Opens the workout picker for the selected days. */
    onPlan: () => void;
    canPlan: boolean;
    /** Saves the plans from today on not done yet to a file. */
    onExport: () => void;
};

/** Planning calendar with the workouts planned for the selected days beside it. Ctrl+click adds
 * or removes a day from the selection. */
export function PlanningPanel({
    plans,
    workouts,
    selectedDays,
    onSelectDays,
    onRemove,
    onReschedule,
    onPlan,
    canPlan,
    onExport,
}: Props) {
    const {
        translate,
        formatDate,
        formatWeekday,
        formatMonth,
        formatDuration,
        formatNumber,
        formatRelativeDay,
    } = useContext(I18nSettingsContext);

    // Re-renders at midnight so the past-day check stays current
    const currentDay = useCurrentDay();
    // yyyy-MM-dd keys compare chronologically as strings
    const today = dayKey(new Date(currentDay));

    const byDay: Record<string, WorkoutPlanListItem[]> = useMemo(() => {
        const res: Record<string, WorkoutPlanListItem[]> = {};
        plans.forEach((plan) => {
            const key = dayKey(new Date(plan.date * 1000));
            if (res[key] === undefined) {
                res[key] = [];
            }
            res[key].push(plan);
        });

        return res;
    }, [plans]);

    const selectedDay = selectedDays[selectedDays.length - 1];
    const multiple = selectedDays.length > 1;
    const selectedPlans = byDay[dayKey(selectedDay)] ?? [];
    const selectedKeys = new Set(selectedDays.map(dayKey));

    // Day the calendar shows, which the wheel moves without touching a multiple selection
    const [calendarDay, setCalendarDay] = useState(selectedDay);

    // Whether the click being handled had Ctrl (or Meta) down: set in the capture phase, before
    // the calendar's own handler calls onChange, which carries no event
    const multiClick = useRef(false);

    const onChange = (value: Date | null) => {
        const multi = multiClick.current;
        multiClick.current = false;
        if (value == null) return;
        setCalendarDay(value);
        if (!multi) {
            onSelectDays([value]);
            return;
        }

        const key = dayKey(value);
        if (selectedKeys.has(key)) {
            // The last selected day stays
            const rest = selectedDays.filter((d) => dayKey(d) != key);
            if (rest.length > 0) onSelectDays(rest);
        } else if (key >= today) {
            // Past days can't be planned, so they never join a multiple selection
            onSelectDays(
                [...selectedDays.filter((d) => dayKey(d) >= today), value].sort(
                    (a, b) => a.getTime() - b.getTime(),
                ),
            );
        }
    };

    // Days are green once every plan was done, whatever the day, and past days red otherwise
    const plannedDayClasses = useMemo(() => {
        const res = new Map<string, string>();
        Object.entries(byDay).forEach(([day, list]) => {
            if (list.length == 0) return;
            if (list.every(isDone)) {
                res.set(day, "planned-day green");
            } else if (day >= today) {
                res.set(day, "planned-day");
            } else {
                res.set(day, "planned-day red");
            }
        });
        return res;
    }, [byDay, today]);

    // Wheel down moves to the next month, keeping the day number where the month has it
    const lastWheel = useRef(0);
    const onWheel = (event: React.WheelEvent) => {
        if (
            event.deltaY == 0 ||
            event.timeStamp - lastWheel.current < WHEEL_MONTH_THROTTLE_MS
        ) {
            return;
        }
        lastWheel.current = event.timeStamp;
        const day = addMonths(calendarDay, event.deltaY > 0 ? 1 : -1);
        setCalendarDay(day);
        // A single selection follows the calendar, a multiple one is kept
        if (!multiple) onSelectDays([day]);
    };

    const isPast = (plan: WorkoutPlanListItem) =>
        dayKey(new Date(plan.date * 1000)) < today;

    const canExport = plans.some((p) => !isPast(p) && !isDone(p));

    // Name of a planned workout with its average duration and workload and when it was last done
    // Signed difference of a done plan's stat from the workout average
    const signed = (diff: number, format: (abs: number) => string) =>
        `${diff < 0 ? "−" : "+"}${format(Math.abs(diff))}`;

    // A stat with its difference from the workout average, when there are others to compare with
    const resultStat = (
        label: string,
        value: number,
        avg: number,
        count: number,
        format: (n: number) => string,
    ) => (
        <span>
            {translate(label)}: <b>{format(value)}</b>
            {count > 1 && avg > 0 && (
                <span className="planning-card-diff">
                    {" "}
                    ({translate("vs_average", [signed(value - avg, format)])})
                </span>
            )}
        </span>
    );

    // Name of a planned workout and, below, the stats of the activity that fulfilled it when done,
    // else its average duration and workload and when it was last done
    const planItemBody = (
        plan: WorkoutPlanListItem,
        workout: WorkoutListItem | undefined,
    ) => (
        <div className="planning-card-body">
            <span className="planning-item-name" title={workout?.name}>
                {workout?.name}
            </span>
            {workout && plan.result && (
                <div className="planning-card-stats">
                    {resultStat(
                        "time",
                        plan.result.time,
                        workout.avgTime,
                        workout.activities,
                        formatDuration,
                    )}
                    {plan.result.load > 0 &&
                        resultStat(
                            "workload",
                            plan.result.load,
                            workout.avgLoad,
                            workout.loadActivities,
                            (n) => formatNumber(n, 0),
                        )}
                </div>
            )}
            {workout && !plan.result && (
                <div className="planning-card-stats">
                    {workout.avgTime > 0 && (
                        <span>
                            {translate("average_duration")}:{" "}
                            <b>{formatDuration(workout.avgTime)}</b>
                        </span>
                    )}
                    {workout.avgLoad > 0 && (
                        <span>
                            {translate("avg_workload")}:{" "}
                            <b>{formatNumber(workout.avgLoad, 0)}</b>
                        </span>
                    )}
                    {workout.latestActivity != null && (
                        <span>
                            {translate("last_done", [
                                formatRelativeDay(workout.latestActivity, true),
                            ])}
                        </span>
                    )}
                </div>
            )}
        </div>
    );

    const dotClass = (plan: WorkoutPlanListItem) => {
        if (isDone(plan)) return "green";
        return isPast(plan) ? "red" : "";
    };

    return (
        <div className="planning-layout planning-panel">
            <div
                className="planning-calendar"
                onWheel={onWheel}
                onClickCapture={(event) => {
                    multiClick.current = event.ctrlKey || event.metaKey;
                }}
                onKeyDownCapture={() => {
                    multiClick.current = false;
                }}
            >
                <div className="planning-calendar-month">
                    <span>{formatMonth(calendarDay.getTime() / 1000)}</span>
                    <Tooltip title={translate("export_planning")}>
                        {/* A disabled button fires no events, so the span triggers the tooltip */}
                        <span>
                            <IconButton
                                size="small"
                                className="no-padding"
                                aria-label={translate("export_planning")}
                                disabled={!canExport}
                                onClick={onExport}
                            >
                                <DownloadIcon fontSize="small" />
                            </IconButton>
                        </span>
                    </Tooltip>
                </div>
                <DateCalendar
                    value={calendarDay}
                    onChange={onChange}
                    // Days of other months are left as blank fillers, still six weeks tall
                    fixedWeekNumber={6}
                    slots={{ calendarHeader: NoCalendarHeader }}
                    slotProps={{
                        day: (ownerState) => {
                            const key = dayKey(ownerState.day);
                            const classes = [
                                plannedDayClasses.get(key),
                                selectedKeys.has(key) && "selected-day",
                            ];
                            return {
                                className:
                                    classes.filter(Boolean).join(" ") ||
                                    undefined,
                            };
                        },
                    }}
                />
            </div>

            <div className="planning-day">
                <div className="planning-day-header">
                    <div className="planning-day-title">
                        {multiple
                            ? translate("n_days_selected", [
                                  String(selectedDays.length),
                              ])
                            : `${formatWeekday(selectedDay.getTime() / 1000)}, ${formatDate(selectedDay.getTime() / 1000)}`}
                    </div>
                    <Button
                        variant="contained"
                        disabled={!canPlan}
                        onClick={onPlan}
                    >
                        {translate("plan_workout")}
                    </Button>
                </div>
                {multiple ? (
                    <ul className="planning-list">
                        {selectedDays.map((day) => {
                            const dayPlans = byDay[dayKey(day)] ?? [];
                            return (
                                <li key={dayKey(day)} className="planning-item">
                                    <span className="planning-item-date">
                                        {formatWeekday(day.getTime() / 1000)},{" "}
                                        {formatDate(day.getTime() / 1000)}
                                    </span>
                                    <span className="planning-item-name planning-item-secondary">
                                        {dayPlans.length == 0
                                            ? "—"
                                            : dayPlans
                                                  .map(
                                                      (p) =>
                                                          workouts.get(
                                                              p.workout,
                                                          )?.name,
                                                  )
                                                  .join(", ")}
                                    </span>
                                </li>
                            );
                        })}
                    </ul>
                ) : selectedPlans.length == 0 ? (
                    <div className="planning-empty">
                        <EventIcon fontSize="large" />
                        <span>{translate("no_planned_workouts")}</span>
                    </div>
                ) : (
                    <ul className="planning-list">
                        {selectedPlans.map((plan) => (
                            <li
                                key={`${plan.date}-${plan.workout}`}
                                className="planning-item planning-card"
                            >
                                <span
                                    className={`planning-item-dot ${dotClass(plan)}`}
                                />
                                {planItemBody(plan, workouts.get(plan.workout))}
                                {!isDone(plan) && (
                                    <IconButton
                                        size="small"
                                        title={translate("reschedule")}
                                        onClick={() => onReschedule(plan)}
                                    >
                                        <EventRepeatIcon fontSize="small" />
                                    </IconButton>
                                )}
                                {!isPast(plan) && !isDone(plan) && (
                                    <IconButton
                                        size="small"
                                        title={translate("delete")}
                                        onClick={() => onRemove(plan)}
                                    >
                                        <DeleteIcon fontSize="small" />
                                    </IconButton>
                                )}
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </div>
    );
}
