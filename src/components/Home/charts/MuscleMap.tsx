import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { MuscleSets } from "@/utils/backend/models";
import { CSSProperties, MouseEvent, useContext, useRef, useState } from "react";
import { MuscleModel } from "../../Exercises/charts/MuscleModel";
import "@/styles/Home/Home.css";

// Size of each model at scale 1, without the empty side margins MuscleModel takes out
const MODEL_WIDTH = 176;
const MODEL_HEIGHT = 400;
// The models grow to the height of the list of muscles, never past this share of the width, so the
// list keeps room by them, nor below this scale
const MAX_MODELS_SHARE = 0.45;
const MIN_SCALE = 0.4;
// Each set counts fully for its primary muscles and 30% for its secondary ones
const PRIMARY_WEIGHT = 1;
const SECONDARY_WEIGHT = 0.3;
// Weighted sets per week of each color stop: none, good, near the limit and excess, the target; past
// it, whatever the excess, it shows as the target
const SETS_COUNTS = [0, 15, 20, 25];
// Sets per week of each color stop, a CSS variable, from none to the target; the colors between two
// stops are blended in hue
const COLOR_STOPS: [number, string][] = [
    [SETS_COUNTS[0], "--muscle-sets-low"],
    [SETS_COUNTS[1], "--muscle-sets-good"],
    [SETS_COUNTS[2], "--muscle-sets-near-limit"],
    [SETS_COUNTS[3], "--muscle-sets-excess"],
];

/// Color of a muscle with `sets` weighted sets per week (0 to the target): blended in HSL between the
/// stops around it, so from blue to red it goes through green, yellow and orange
const setsColor = (sets: number): string => {
    const next = COLOR_STOPS.findIndex(([stop]) => stop >= sets);
    const [to, toColor] = COLOR_STOPS[next];
    if (next === 0 || to === sets) {
        return `var(${toColor})`;
    }
    const [from, fromColor] = COLOR_STOPS[next - 1];
    const t = (sets - from) / (to - from);
    return `color-mix(in hsl, var(${fromColor}), var(${toColor}) ${t * 100}%)`;
};

// Color of each whole number of sets per week, from none to the target
const SETS_COLORS = Array.from({ length: SETS_COUNTS[3] + 1 }, (_, i) =>
    setsColor(i),
);

/// Index in `SETS_COLORS` of `sets` weighted sets per week, the target's past it
const setsLevel = (sets: number): number =>
    Math.min(Math.max(0, sets), SETS_COUNTS[3]);

// Legend of the colors: one gradient of every level, from none to past the target
const LEGEND_GRADIENT = `linear-gradient(to right, ${SETS_COLORS.join(", ")})`;

interface HoverState {
    muscle: string;
    /// Tooltip position within the container
    style: CSSProperties;
}

interface MuscleMapProps {
    /// Sets by muscle name, only of the muscles worked
    data: Record<string, MuscleSets>;
    /// Weeks of the period with some strength training, which the sets of every muscle are spread over
    strengthWeeks: number;
}

/// Front and back body maps of the muscles worked in a period, painted by the level of weighted sets
/// per week they had over the weeks of the period with strength training, the muscles ranked by them with a bar, and the
/// legend of the colors. Past the weekly target, a muscle always takes the excess color. Hovering a
/// muscle shows its sets per week and the exercises that worked it, by whether they did as primary or
/// secondary.
export function MuscleMap({ data, strengthWeeks }: MuscleMapProps) {
    const { translate, formatNumber } = useContext(I18nSettingsContext);
    const { exerciseName } = useContext(AppContext);
    const containerRef = useRef<HTMLDivElement>(null);
    const [hover, setHover] = useState<HoverState | undefined>(undefined);
    const [barsHeight, setBarsHeight] = useState(0);
    const [bodyWidth, setBodyWidth] = useState(0);

    // Ref callback that keeps `set` up to date with a dimension of the element: on attach and on
    // resize, the returned cleanup running on detach
    const measure =
        (set: (size: number) => void, dimension: "width" | "height") =>
        (el: HTMLDivElement) => {
            const update = () => set(el.getBoundingClientRect()[dimension]);
            update();
            const observer = new ResizeObserver(update);
            observer.observe(el);
            return () => observer.disconnect();
        };
    const measureBars = measure(setBarsHeight, "height");

    const scale =
        barsHeight > 0
            ? Math.max(
                  MIN_SCALE,
                  Math.min(
                      barsHeight / MODEL_HEIGHT,
                      (bodyWidth * MAX_MODELS_SHARE) / (2 * MODEL_WIDTH),
                  ),
              )
            : MIN_SCALE;

    // Weighted sets per week with strength training, rounded up. Sets from activities of other sports
    // can leave a muscle worked in a period without strength weeks, so it counts at least one
    const perWeek = (muscle: string) => {
        const sets = data[muscle];
        return Math.ceil(
            (sets.primary * PRIMARY_WEIGHT +
                sets.secondary * SECONDARY_WEIGHT) /
                Math.max(1, strengthWeeks),
        );
    };

    // Most worked first
    const muscles = Object.keys(data).sort((a, b) => perWeek(b) - perWeek(a));
    const levels: string[][] = SETS_COLORS.map(() => []);
    for (const muscle of muscles) {
        levels[setsLevel(perWeek(muscle))].push(muscle);
    }
    const half = Math.ceil(muscles.length / 2);
    const columns = [muscles.slice(0, half), muscles.slice(half)];

    const onHover = (muscle: string | undefined, event: MouseEvent) => {
        const rect = containerRef.current?.getBoundingClientRect();
        // Only the muscles worked show a tooltip
        if (!muscle || !Object.hasOwn(data, muscle) || !rect) {
            setHover(undefined);
            return;
        }
        const x = event.clientX - rect.left;
        // Opens towards the center of the window, so it never overflows its right edge
        const horizontal =
            event.clientX > window.innerWidth / 2
                ? { right: rect.width - x }
                : { left: x };
        setHover({
            muscle,
            style: {
                ...horizontal,
                top: event.clientY - rect.top,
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
                    .filter((e) => e.isPrimary === isPrimary)
                    .map((e) => exerciseName(e.exCat, e.exId))
                    .sort((a, b) => a.localeCompare(b)),
            }))
            .filter(({ names }) => names.length > 0);

    return (
        <div className="muscle-map" ref={containerRef}>
            <div
                className="muscle-map-body"
                ref={measure(setBodyWidth, "width")}
            >
                <div className="muscle-map-models">
                    <MuscleModel
                        levels={levels}
                        colors={SETS_COLORS}
                        scale={scale}
                        onHover={onHover}
                    />
                </div>
                {muscles.length === 0 && (
                    <div className="muscle-bars home-empty" ref={measureBars}>
                        {translate("no_muscle_sets")}
                    </div>
                )}
                {muscles.length > 0 && (
                    <div className="muscle-bars" ref={measureBars}>
                        {columns.map((column, idx) => (
                            <div key={idx}>
                                {column.map((muscle) => {
                                    const sets = perWeek(muscle);
                                    return (
                                        <div
                                            key={muscle}
                                            className="muscle-bar"
                                        >
                                            <span>
                                                {translate("muscle_" + muscle)}
                                            </span>
                                            <span className="muscle-bar-track">
                                                <span
                                                    style={{
                                                        width: `${Math.min(1, sets / SETS_COUNTS[3]) * 100}%`,
                                                        background:
                                                            SETS_COLORS[
                                                                setsLevel(sets)
                                                            ],
                                                    }}
                                                />
                                            </span>
                                            <span className="num">
                                                {formatNumber(sets, 0)}
                                            </span>
                                        </div>
                                    );
                                })}
                            </div>
                        ))}
                    </div>
                )}
            </div>
            <div className="home-legend muscle-map-legend">
                <span>
                    0
                    <span
                        className="legend-gradient"
                        style={{ background: LEGEND_GRADIENT }}
                    />
                    +{SETS_COUNTS[3]}
                </span>
            </div>
            {hover && (
                <div
                    className="heatmap-tooltip muscle-map-tooltip"
                    style={hover.style}
                >
                    {describe(hover.muscle)}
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
