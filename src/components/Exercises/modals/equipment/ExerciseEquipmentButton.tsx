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

/** Opens the equipment of the exercise in each zone. Not shown while the catalog is empty. */
export function ExerciseEquipmentButton({
    exercise,
    unilateral,
    onChange,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const { reloadUnloadableWorkouts } = useContext(AppContext);
    const loadingTask = useLoadingTask();
    const [equipment] = useBackendList(BackendClient.getEquipment, []);
    const [zones] = useBackendList(BackendClient.getEquipmentZones, []);
    const [loadings, setLoadings] = useState(exercise.loadings);
    const [selectedZone, setSelectedZone] = useState<number | null>(null);
    // The first one it has equipment in, until another is chosen
    const zone =
        selectedZone ??
        zones.find(({ id }) => loadings.some((l) => l.zone == id))?.id ??
        zones[0]?.id;
    const [opened, setOpened] = useState(false);

    const changeLoading = (changed: ExerciseLoading) => {
        loadingTask(
            BackendClient.setExerciseLoading(
                exercise.category,
                exercise.id,
                zone,
                changed.bar == null &&
                    changed.ballast == null &&
                    !changed.bands &&
                    !changed.plates
                    ? null
                    : changed,
            ),
        ).then(() => {
            // Kept even if emptied, so the zone shown doesn't change
            setSelectedZone(zone);
            setLoadings((prevs) => [
                ...prevs.filter((l) => l.zone != zone),
                { zone, loading: changed },
            ]);
            onChange();
            reloadUnloadableWorkouts();
        });
    };

    if (equipment.length == 0 || zone == null) {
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
                    zones={zones}
                    zone={zone}
                    onZoneChange={setSelectedZone}
                    equipment={equipment.filter((e) => e.zone == zone)}
                    loading={
                        loadings.find((l) => l.zone == zone)?.loading ??
                        NO_EQUIPMENT
                    }
                    unilateral={unilateral}
                    onChange={changeLoading}
                    onClose={() => setOpened(false)}
                />
            )}
        </>
    );
}
