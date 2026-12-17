import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ExerciseKey, WorkoutUtils } from "@/utils/WorkoutUtils";
import { CSSProperties, MouseEvent, useContext, useState } from "react";
import { MuscleModel } from "./MuscleModel";
import "@/styles/Home/Home.css";

// Gap between the pointer and the tooltip
const TOOLTIP_OFFSET = 12;

interface HoverState {
    muscle: string;
    /// Tooltip position in the window
    style: CSSProperties;
}

type Props = {
    exercises: ExerciseKey[];
    scale?: number;
};

/// Front and back body models of the muscles `exercises` work, red the primary ones and yellow the
/// secondary ones. Hovering a muscle shows the exercises that work it, by whether they do as primary
/// or secondary, like the muscle map of the home.
export function ExercisesMuscleModel({ exercises, scale }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const { exercisesCatalog } = useContext(AppContext);
    const [hover, setHover] = useState<HoverState | undefined>(undefined);

    const worked = WorkoutUtils.workedMuscles(exercises, exercisesCatalog);

    const onHover = (muscle: string | undefined, event: MouseEvent) => {
        // Only the muscles worked show a tooltip
        if (
            !muscle ||
            !(
                worked.primary.includes(muscle) ||
                worked.secondary.includes(muscle)
            )
        ) {
            setHover(undefined);
            return;
        }
        // Fixed, so the scrolling content of a dialog doesn't cut it. Opens towards the center of the
        // window, so it never overflows its right edge
        const horizontal =
            event.clientX > window.innerWidth / 2
                ? { right: window.innerWidth - event.clientX + TOOLTIP_OFFSET }
                : { left: event.clientX + TOOLTIP_OFFSET };
        setHover({
            muscle,
            style: {
                ...horizontal,
                position: "fixed",
                top: event.clientY + TOOLTIP_OFFSET,
            },
        });
    };

    // Names of the exercises that work the muscle in each role, leaving out the roles with none
    const exercisesByRole = (muscle: string) =>
        [true, false]
            .map((isPrimary) => ({
                role: isPrimary ? "worked_as_primary" : "worked_as_secondary",
                names: worked.exercises
                    .filter((e) =>
                        (isPrimary
                            ? e.primaryMuscles
                            : e.secondaryMuscles
                        ).includes(muscle),
                    )
                    .map((e) => e.label)
                    .sort((a, b) => a.localeCompare(b)),
            }))
            .filter(({ names }) => names.length > 0);

    return (
        <div className="muscle-map exercises-muscle-model">
            <MuscleModel
                primary={worked.primary}
                secondary={worked.secondary}
                scale={scale}
                onHover={onHover}
            />
            {hover && (
                <div
                    className="heatmap-tooltip muscle-map-tooltip"
                    style={hover.style}
                >
                    {translate("muscle_" + hover.muscle)}
                    {exercisesByRole(hover.muscle).map(({ role, names }) => (
                        <div key={role} className="muscle-map-role">
                            {translate(role)}
                            <ul>
                                {names.map((name) => (
                                    <li key={name}>{name}</li>
                                ))}
                            </ul>
                        </div>
                    ))}
                </div>
            )}
        </div>
    );
}
