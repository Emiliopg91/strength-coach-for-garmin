import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useBackendList } from "@/hooks/useBackendList";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { ExerciseDetails, ExerciseLoading } from "@/utils/backend/models";
import FitnessCenterIcon from "@mui/icons-material/FitnessCenter";
import { IconButton, Tooltip } from "@mui/material";
import { useContext, useState } from "react";
import { ExerciseEquipmentModal } from "./ExerciseEquipmentModal";

type Props = {
    exercise: ExerciseDetails;
    /** Current value, which may have changed since the details were read. */
    unilateral: boolean;
    /** Called once the equipment has been changed. */
    onChange: () => void;
};

const NO_EQUIPMENT: ExerciseLoading = {
    bar: null,
    ballast: null,
    dumbbells: null,
    bands: false,
    plates: false,
};

/** Opens the equipment of the exercise. Not shown while the catalog is empty. */
export function ExerciseEquipmentButton({
    exercise,
    unilateral,
    onChange,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const { reloadUnloadableWorkouts } = useContext(AppContext);
    const loadingTask = useLoadingTask();
    const [equipment] = useBackendList(BackendClient.getEquipment, []);
    const [loading, setLoading] = useState(exercise.loading ?? NO_EQUIPMENT);
    const [opened, setOpened] = useState(false);

    const changeLoading = (changed: ExerciseLoading) => {
        loadingTask(
            BackendClient.setExerciseLoading(
                exercise.category,
                exercise.id,
                changed.bar == null &&
                    changed.ballast == null &&
                    !changed.bands &&
                    !changed.plates
                    ? null
                    : changed,
            ),
        ).then(() => {
            setLoading(changed);
            onChange();
            reloadUnloadableWorkouts();
        });
    };

    if (equipment.length == 0) {
        return null;
    }

    return (
        <>
            <Tooltip title={translate("equipment")}>
                <IconButton
                    onClick={() => setOpened(true)}
                    aria-label={translate("equipment")}
                >
                    <FitnessCenterIcon />
                </IconButton>
            </Tooltip>
            {opened && (
                <ExerciseEquipmentModal
                    equipment={equipment}
                    loading={loading}
                    unilateral={unilateral}
                    onChange={changeLoading}
                    onClose={() => setOpened(false)}
                />
            )}
        </>
    );
}
