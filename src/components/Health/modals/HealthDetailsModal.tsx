import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { DailyHealthItem } from "@/utils/backend/models";
import { HealthUtils } from "@/utils/HealthUtils";
import { Modal } from "@/components/Dialogs/Modal";
import { ReactNode, useContext } from "react";
import { MacrosForm } from "./MacrosForm";

const NONE = "-";

/** A metric of a group: its label and value as shown. */
type Metric = [label: string, value: ReactNode];

type Props = {
    day: DailyHealthItem;
    onClose: () => void;
    /** The macros of the day were saved */
    onSaved: () => void;
};

/** Every health metric of a day, grouped by what it is about. */
export function HealthDetailsModal({ day, onClose, onSaved }: Props) {
    const { translate, formatDate, formatNumber, formatTime, formatPercent } =
        useContext(I18nSettingsContext);
    const value = (v: number | null, unit = "") =>
        v == null ? NONE : `${formatNumber(v, 0)}${unit}`;
    const hrvStatus = HealthUtils.hrvStatus(day);
    const asleep = HealthUtils.sleepSeconds(day);
    const time = (v: number | null) => (v == null ? NONE : formatTime(v));
    const sleepWindow =
        day.sleepStart == null && day.sleepEnd == null
            ? NONE
            : `${time(day.sleepStart)} – ${time(day.sleepEnd)}`;
    // A stage of the sleep with its share of the time asleep
    const stage = (seconds: number | null) =>
        seconds == null
            ? NONE
            : asleep
              ? `${HealthUtils.sleepTime(seconds)} (${formatPercent(seconds / asleep, 0)})`
              : HealthUtils.sleepTime(seconds);
    // The time awake with its share of the time in bed, asleep or not
    const inBed =
        day.awakeSeconds == null ? undefined : (asleep ?? 0) + day.awakeSeconds;
    const awake =
        day.awakeSeconds == null
            ? NONE
            : inBed
              ? `${HealthUtils.sleepTime(day.awakeSeconds)} (${formatPercent(day.awakeSeconds / inBed, 0)})`
              : HealthUtils.sleepTime(day.awakeSeconds);
    const balance = HealthUtils.calorieBalance(day);

    const groups: [title: string, metrics: Metric[]][] = [
        [
            "stress",
            [
                ["health_stress_average", value(day.stress)],
                ["body_battery_at_wake", value(day.bodyBatteryAtWake)],
                ["body_battery_latest", value(day.bodyBatteryLatest)],
                [
                    "body_battery_charged",
                    day.bodyBatteryCharged == null
                        ? NONE
                        : `+${value(day.bodyBatteryCharged)}`,
                ],
                [
                    "body_battery_drained",
                    day.bodyBatteryDrained == null
                        ? NONE
                        : `−${value(day.bodyBatteryDrained)}`,
                ],
            ],
        ],
        [
            "health_activity",
            [
                ["daily_steps", value(day.steps)],
                ["steps_goal", value(day.stepsGoal)],
                ["moderate_minutes", value(day.moderateMinutes, " min")],
                ["vigorous_minutes", value(day.vigorousMinutes, " min")],
            ],
        ],
        [
            "calories",
            [
                ["consumed_calories", value(day.caloriesConsumed, " kcal")],
                ["active_calories", value(day.caloriesActive, " kcal")],
                ["total_calories", value(day.caloriesTotal, " kcal")],
                [
                    "calorie_balance",
                    balance === undefined
                        ? NONE
                        : `${balance > 0 ? "+" : balance < 0 ? "−" : ""}${value(Math.abs(balance), " kcal")}`,
                ],
                // Those logged in Connect can't be edited
                ...(day.macrosLogged
                    ? (["protein", "carbs", "fat"] as const).map(
                          (key): Metric => [key, value(day[key], " g")],
                      )
                    : []),
            ],
        ],
        [
            "sleep",
            [
                ["sleep_window", sleepWindow],
                [
                    "sleep_duration",
                    asleep === undefined ? NONE : HealthUtils.sleepTime(asleep),
                ],
                ["deep_sleep", stage(day.deepSleepSeconds)],
                ["light_sleep", stage(day.lightSleepSeconds)],
                ["rem_sleep", stage(day.remSleepSeconds)],
                ["sleep_awake", awake],
                ["sleep_score", value(day.sleepScore)],
                ["sleep_stress", value(day.sleepStress)],
                [
                    "hrv",
                    <span
                        key="hrv"
                        className={hrvStatus ? `hrv-${hrvStatus}` : undefined}
                    >
                        {value(day.hrv, " ms")}
                    </span>,
                ],
                [
                    "hrv_baseline",
                    day.hrvBaselineLow == null || day.hrvBaselineHigh == null
                        ? NONE
                        : `${day.hrvBaselineLow}-${day.hrvBaselineHigh} ms`,
                ],
                ["resting_hr", value(day.restingHr, " bpm")],
            ],
        ],
    ];

    return (
        <Modal
            onClose={onClose}
            header={<span>{formatDate(day.date)}</span>}
            body={
                <>
                    {day.pending && (
                        <p className="health-details-pending">
                            {translate("health_day_pending")}
                        </p>
                    )}
                    {groups.map(([title, metrics]) => (
                        <fieldset key={title} className="health-details-group">
                            <legend>{translate(title)}</legend>
                            <table>
                                <colgroup>
                                    <col className="col-200" />
                                    <col className="col-150" />
                                </colgroup>
                                <tbody>
                                    {metrics.map(([label, shown]) => (
                                        <tr key={label}>
                                            <td>{translate(label)}:</td>
                                            <td className="num">{shown}</td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                            {title === "calories" && !day.macrosLogged && (
                                <MacrosForm
                                    day={day}
                                    onSaved={() => {
                                        onSaved();
                                        onClose();
                                    }}
                                />
                            )}
                        </fieldset>
                    ))}
                </>
            }
        />
    );
}
