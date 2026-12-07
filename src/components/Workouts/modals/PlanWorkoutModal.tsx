import { useContext, useState } from "react";
import {
    Button,
    FormControl,
    InputLabel,
    MenuItem,
    Select,
} from "@mui/material";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { WorkoutListItem } from "@/utils/backend/models";
import { Modal } from "@/components/Dialogs/Modal";

type Props = {
    days: Date[];
    workouts: WorkoutListItem[];
    onAdd: (workout: number) => void;
    onClose: () => void;
};

export function PlanWorkoutModal({ days, workouts, onAdd, onClose }: Props) {
    const { translate, formatDate } = useContext(I18nSettingsContext);
    // 0 when there is none: ids start at 1
    const [workout, setWorkout] = useState(workouts[0]?.id ?? 0);

    return (
        <Modal
            size="xs"
            onClose={onClose}
            header={<span>{translate("plan_workout")}</span>}
            body={
                <>
                    <div className="plan-modal-date">
                        {days
                            .map((day) =>
                                formatDate(Math.floor(day.getTime() / 1000)),
                            )
                            .join(", ")}
                    </div>
                    <FormControl fullWidth size="small">
                        <InputLabel id="plan-workout-label">
                            {translate("workout")}
                        </InputLabel>
                        <Select
                            labelId="plan-workout-label"
                            label={translate("workout")}
                            value={workout}
                            onChange={(e) => setWorkout(Number(e.target.value))}
                        >
                            {workouts.map((w) => (
                                <MenuItem key={w.id} value={w.id}>
                                    {w.name}
                                </MenuItem>
                            ))}
                        </Select>
                    </FormControl>
                    <hr />
                    <Button
                        variant="contained"
                        className="full-width-button"
                        disabled={workout == 0}
                        onClick={() => onAdd(workout)}
                    >
                        {translate("add")}
                    </Button>
                </>
            }
        />
    );
}
