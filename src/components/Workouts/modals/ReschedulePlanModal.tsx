import { useContext, useState } from "react";
import { Button } from "@mui/material";
import { DatePicker } from "@mui/x-date-pickers/DatePicker";
import { addDays, isSameDay, startOfDay } from "date-fns";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { WorkoutPlanListItem } from "@/utils/backend/models";
import { Modal } from "@/components/Dialogs/Modal";

type Props = {
    /** The plan to move, not done yet */
    plan: WorkoutPlanListItem;
    plans: WorkoutPlanListItem[];
    workoutName: string | undefined;
    onReschedule: (day: Date) => void;
    onClose: () => void;
};

/** Picks the new day of a plan, among those from today on without its workout. */
export function ReschedulePlanModal({
    plan,
    plans,
    workoutName,
    onReschedule,
    onClose,
}: Props) {
    const { translate, formatDate } = useContext(I18nSettingsContext);
    const today = startOfDay(new Date());
    const planDay = new Date(plan.date * 1000);
    const missed = planDay < today;

    const isTaken = (day: Date) =>
        plans.some(
            (p) =>
                p.workout == plan.workout &&
                isSameDay(new Date(p.date * 1000), day),
        );

    // The first free day after that of the plan, or from today on if it was missed
    const [day, setDay] = useState<Date | null>(() => {
        let first = missed ? today : planDay;
        while (isTaken(first)) first = addDays(first, 1);
        return first;
    });
    const canSave =
        day != null && !isNaN(day.getTime()) && day >= today && !isTaken(day);

    return (
        <Modal
            size="xs"
            onClose={onClose}
            header={<span>{translate("reschedule")}</span>}
            body={
                <>
                    <div className="plan-modal-date">
                        {workoutName} · {formatDate(plan.date)}
                    </div>
                    <DatePicker
                        label={translate("date")}
                        value={day}
                        disablePast
                        shouldDisableDate={isTaken}
                        onChange={setDay}
                        slotProps={{
                            textField: { size: "small", fullWidth: true },
                        }}
                    />
                    {missed && (
                        <p className="plan-modal-hint">
                            {translate("reschedule_missed_hint")}
                        </p>
                    )}
                    <hr />
                    <Button
                        variant="contained"
                        className="full-width-button"
                        disabled={!canSave}
                        onClick={() => canSave && onReschedule(day)}
                    >
                        {translate("reschedule")}
                    </Button>
                </>
            }
        />
    );
}
