import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { MuscleSets } from "@/utils/backend/models";
import { CSSProperties, MouseEvent, useContext, useRef, useState } from "react";
import { MuscleModel } from "../../Exercises/charts/MuscleModel";
import { mixHsl } from "@/utils/ColorUtils";
import {
    EXCESS_COLOR,
    MUSCLE_BLUE_HIGH,
    MUSCLE_BLUE_LOW,
    NEAR_LIMIT_COLOR,
} from "../homeColors";
import "@/styles/Home/Home.css";

// Size of each model at scale 1, without the empty side margins MuscleModel takes out
const MODEL_WIDTH = 176;
const MODEL_HEIGHT = 400;
// The models grow to the height of the list of muscles, never past this share of the width, so the
// list keeps room by them, nor below this scale
const MAX_MODELS_SHARE = 0.45;
const MIN_SCALE = 0.4;
// Each set counts fully for its primary muscles and half for its secondary ones
const PRIMARY_WEIGHT = 1;
const SECONDARY_WEIGHT = 0.35;
// Weighted sets per week a muscle should get; past it, whatever the excess, it shows as one
const TARGET_SETS = 20;
// Most sets per week painted blue; from there to the target, nearing the limit
const BLUE_SETS = 15;
// Gap between the pointer and the tooltip
const TOOLTIP_OFFSET = 12;

/// Color of a muscle with `sets` weighted sets per week: from the low to the high blue up to
/// `BLUE_SETS`, then from the near limit color towards the excess one up to the target, and the
/// excess color past it
const setsColor = (sets: number): string => {
    if (sets <= BLUE_SETS) {
        return mixHsl(
            MUSCLE_BLUE_LOW,
            MUSCLE_BLUE_HIGH,
            (Math.max(1, sets) - 1) / (BLUE_SETS - 1),
        );
    }
    if (sets > TARGET_SETS) {
        return EXCESS_COLOR;
    }
    return mixHsl(
        NEAR_LIMIT_COLOR,
        EXCESS_COLOR,
        (sets - BLUE_SETS - 1) / (TARGET_SETS - BLUE_SETS),
    );
};

// Color of each whole number of sets per week, from 1 to one past the target
const SETS_COLORS = Array.from({ length: TARGET_SETS + 1 }, (_, i) =>
    setsColor(i + 1),
);

/// Index in `SETS_COLORS` of `sets` weighted sets per week
const setsLevel = (sets: number): number =>
    Math.min(Math.max(1, sets), TARGET_SETS + 1) - 1;

// Swatch of a range of sets per week: the gradient of its colors, or the one color it has
const swatch = (from: number, to: number) => {
    const colors = SETS_COLORS.slice(setsLevel(from), setsLevel(to) + 1);
    return colors.length === 1
        ? colors[0]
        : `linear-gradient(to right, ${colors.join(", ")})`;
};

const LEGEND = [
    { label: `1 - ${BLUE_SETS}`, background: swatch(1, BLUE_SETS), wide: true },
    {
        label: `${BLUE_SETS + 1} - ${TARGET_SETS}`,
        background: swatch(BLUE_SETS + 1, TARGET_SETS),
        wide: true,
    },
    {
        label: `+${TARGET_SETS}`,
        background: swatch(TARGET_SETS + 1, TARGET_SETS + 1),
        wide: false,
    },
];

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
                ? { right: rect.width - x + TOOLTIP_OFFSET }
                : { left: x + TOOLTIP_OFFSET };
        setHover({
            muscle,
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
                                                        width: `${Math.min(1, sets / TARGET_SETS) * 100}%`,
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
                {LEGEND.map(({ label, background, wide }) => (
                    <span key={label}>
                        <span
                            className={
                                wide ? "legend-square wide" : "legend-square"
                            }
                            style={{ background }}
                        />
                        {label}
                    </span>
                ))}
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
