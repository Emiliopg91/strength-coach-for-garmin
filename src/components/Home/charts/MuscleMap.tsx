import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { MuscleSets } from "@/utils/backend/models";
import { CSSProperties, MouseEvent, useContext, useRef, useState } from "react";
import { MuscleModel } from "../../Exercises/charts/MuscleModel";
import { heatColor } from "./Heatmap";
import "@/styles/Home/Home.css";

// Fits both models in the 180px tall chart row
const SCALE = 0.44;
// Each set counts fully for its primary muscles and half for its secondary ones
const PRIMARY_WEIGHT = 1;
const SECONDARY_WEIGHT = 0.35;
// Weighted sets per week at which the heatmap scale reaches full green
const TARGET_SETS = 16;
// Weighted sets per week from which the color, shifting from green through yellow, stays red
const EXCESS_SETS = 20;
// Evenly spaced, so the legend labels match their place in the gradient
const LEGEND_SETS = [EXCESS_SETS, TARGET_SETS, Math.floor(TARGET_SETS / 2), 0];
// Gap between the pointer and the tooltip
const TOOLTIP_OFFSET = 12;

/// Color of a muscle with `sets` weighted sets per week
const setsColor = (sets: number): string => {
    if (sets <= TARGET_SETS) {
        return heatColor(sets / TARGET_SETS);
    }
    const excess = Math.min(
        1,
        (sets - TARGET_SETS) / (EXCESS_SETS - TARGET_SETS),
    );
    // Hue from green (120) to red (0)
    return `hsl(${120 * (1 - excess)}, 100%, 50%)`;
};

interface HoverState {
    muscles: string[];
    /// Tooltip position within the container
    style: CSSProperties;
}

interface MuscleMapProps {
    /// Sets by muscle name, only of the muscles worked
    data: Record<string, MuscleSets>;
}

/// Front and back body maps of the muscles worked in a period, painted by the weighted sets per week
/// they had over the weeks they were worked, with the color scale of the heatmap up to 12 and
/// shifting progressively to red at 24, and the legend of the scale. Hovering a muscle shows its
/// sets per week and the exercises that worked it, by whether they did as primary or secondary.
export function MuscleMap({ data }: MuscleMapProps) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const { exerciseName } = useContext(AppContext);
    const containerRef = useRef<HTMLDivElement>(null);
    const [hover, setHover] = useState<HoverState | undefined>(undefined);

    // Weighted sets per week it was worked, rounded up: worked muscles always have some sets and weeks
    const perWeek = (muscle: string) => {
        const sets = data[muscle];
        return Math.ceil(
            (sets.primary * PRIMARY_WEIGHT +
                sets.secondary * SECONDARY_WEIGHT) /
                sets.weeks,
        );
    };

    // One level per muscle, fewest sets first, so a region showing several muscles takes the
    // color of the one with the most
    const muscles = Object.keys(data).sort((a, b) => perWeek(a) - perWeek(b));
    const levels = muscles.map((muscle) => [muscle]);
    const colors = muscles.map((muscle) => setsColor(perWeek(muscle)));

    const onHover = (
        regionMuscles: string[] | undefined,
        event: MouseEvent,
    ) => {
        const rect = containerRef.current?.getBoundingClientRect();
        // Only the muscles worked: a region with none of them shows no tooltip
        const muscles = regionMuscles?.filter((m) => Object.hasOwn(data, m));
        if (!muscles?.length || !rect) {
            setHover(undefined);
            return;
        }
        const x = event.clientX - rect.left;
        // Opens towards the center of the window, so it never overflows its right edge
        const horizontal =
            event.clientX > window.innerWidth / 2
                ? { right: rect.width - x + TOOLTIP_OFFSET }
                : { left: x + TOOLTIP_OFFSET };
        setHover({
            muscles,
            style: {
                ...horizontal,
                top: event.clientY - rect.top + TOOLTIP_OFFSET,
            },
        });
    };

    const describe = (muscle: string) =>
        `${translate("muscle_" + muscle)}: ${translate("sets_per_week", [
            formatNumber(perWeek(muscle), 0),
        ])}`;

    // Names of the exercises that worked the muscle in each role, leaving out the roles with none
    const exercisesByRole = (muscle: string) =>
        [true, false]
            .map((isPrimary) => ({
                role: isPrimary ? "worked_as_primary" : "worked_as_secondary",
                names: data[muscle].exercises
                    .filter((e) => e.is_primary === isPrimary)
                    .map((e) => exerciseName(e.ex_cat, e.ex_id))
                    .sort((a, b) => a.localeCompare(b)),
            }))
            .filter(({ names }) => names.length > 0);

    return (
        <div className="chart-container muscle-map" ref={containerRef}>
            <MuscleModel
                levels={levels}
                colors={colors}
                scale={SCALE}
                onHover={onHover}
            />
            <div className="muscle-map-legend">
                <span
                    style={{
                        background: `linear-gradient(${LEGEND_SETS.map(setsColor).join(", ")})`,
                    }}
                />
                <div>
                    {LEGEND_SETS.map((sets) => (
                        <span key={sets}>
                            {sets}
                            {sets === EXCESS_SETS && "+"}
                        </span>
                    ))}
                </div>
            </div>
            {hover && (
                <div
                    className="heatmap-tooltip muscle-map-tooltip"
                    style={hover.style}
                >
                    {hover.muscles.map((muscle) => (
                        <div key={muscle}>
                            {describe(muscle)}
                            {exercisesByRole(muscle).map(({ role, names }) => (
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
                    ))}
                </div>
            )}
        </div>
    );
}
