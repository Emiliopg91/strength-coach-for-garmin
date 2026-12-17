import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { HeatmapDay, heatmapWeeks } from "@/utils/HeatmapUtils";
import { usePickerAdapter } from "@mui/x-date-pickers/hooks";
import { CSSProperties, MouseEvent, useContext, useRef, useState } from "react";
import { GREEN_LEVELS } from "../homeColors";
import "@/styles/Home/Home.css";

// Load from which a day takes the brightest level; the levels split it evenly
const LOAD_SCALE_MAX = 100;
// Side of each level's square, lowest first, and of the dot of the rest days
const LEVEL_SIZES = [9, 12, 15, 17];
const REST_SIZE = 4;
const REST_COLOR = "#ffffff30";
const RECORD_STROKE = "#ffff00";
const RECORD_STROKE_WIDTH = 2.5;
// Distance between the centers of two cells in the full design, which the cells scale with when the
// width gives them another one, and room for the labels, which keep their size
const STEP = 20;
const LABELS_WIDTH = 44;
const MONTHS_HEIGHT = 18;
// Room a short month name takes at the right edge
const MONTH_LABEL_WIDTH = 30;
// Weekdays labelled on the left: every other one from the first
const LABELLED_DAYS = [0, 2, 4];
const TOOLTIP_OFFSET = 12;

const loadLevel = (load: number) =>
    Math.min(
        GREEN_LEVELS.length - 1,
        Math.floor((load / LOAD_SCALE_MAX) * GREEN_LEVELS.length),
    );

interface HoverState {
    day: HeatmapDay;
    /// Tooltip position within the container
    style: CSSProperties;
}

interface HeatmapProps {
    data: [number, number][][] | undefined;
}

/// Load of each day of the last year, in weeks from left to right, the days with records outlined, with
/// its legend
export function Heatmap({ data }: HeatmapProps) {
    const {
        translate,
        formatDate,
        formatNumber,
        formatShortWeekday,
        formatShortMonth,
    } = useContext(I18nSettingsContext);
    const adapter = usePickerAdapter();
    const containerRef = useRef<HTMLDivElement | null>(null);
    const [hover, setHover] = useState<HoverState | undefined>(undefined);
    const [containerWidth, setContainerWidth] = useState(0);

    // Measures the width on attach and on resize; the returned cleanup runs on detach
    const attachContainer = (el: HTMLDivElement) => {
        containerRef.current = el;
        // Right away, so the first paint already has it
        setContainerWidth(el.getBoundingClientRect().width);
        const observer = new ResizeObserver(([entry]) =>
            setContainerWidth(entry.contentRect.width),
        );
        observer.observe(el);
        return () => {
            observer.disconnect();
            containerRef.current = null;
        };
    };

    if (!data) {
        return null;
    }

    const today = new Date();
    const weeks = heatmapWeeks(data, today, (date) =>
        adapter.startOfWeek(date),
    );
    const seconds = (date: Date) => date.getTime() / 1000;

    // Month name over the first week holding its 1st day, skipped on the first week unless it starts there
    const months = weeks.flatMap((week, idx) => {
        const first = week.find(
            (day) => day !== null && day.date.getDate() === 1,
        );
        return first ? [{ idx, date: first.date }] : [];
    });
    // Weekday names, from a whole week
    const fullWeek = weeks.find((week) => week.every((day) => day !== null))!;

    // The weeks fill the width left by the labels
    const step =
        containerWidth > 0
            ? (containerWidth - LABELS_WIDTH) / weeks.length
            : STEP;
    const ratio = step / STEP;
    const width = LABELS_WIDTH + weeks.length * step;
    const height = MONTHS_HEIGHT + 7 * step;
    const cx = (week: number) => LABELS_WIDTH + week * step + step / 2;
    const cy = (weekday: number) => MONTHS_HEIGHT + weekday * step + step / 2;

    const onHover = (day: HeatmapDay, event: MouseEvent) => {
        const rect = containerRef.current?.getBoundingClientRect();
        if (!rect) {
            return;
        }
        const x = event.clientX - rect.left;
        const horizontal =
            event.clientX > window.innerWidth / 2
                ? { right: rect.width - x + TOOLTIP_OFFSET }
                : { left: x + TOOLTIP_OFFSET };
        setHover({
            day,
            style: {
                ...horizontal,
                top: event.clientY - rect.top + TOOLTIP_OFFSET,
            },
        });
    };

    const cell = (day: HeatmapDay) => {
        if (day.load === 0) {
            return { size: REST_SIZE * ratio, color: REST_COLOR };
        }
        const level = loadLevel(day.load);
        return {
            size: LEVEL_SIZES[level] * ratio,
            color: GREEN_LEVELS[level],
        };
    };

    return (
        <>
            <div className="home-section-header">
                <h2>{translate("last_12_months")}</h2>
                <div className="home-legend">
                    <span>
                        {translate("rest_day")}
                        <span className="heat-scale">
                            <span
                                style={{
                                    width: REST_SIZE,
                                    height: REST_SIZE,
                                    background: REST_COLOR,
                                }}
                            />
                            {GREEN_LEVELS.map((color, idx) => (
                                <span
                                    key={color}
                                    style={{
                                        width: LEVEL_SIZES[idx],
                                        height: LEVEL_SIZES[idx],
                                        background: color,
                                    }}
                                />
                            ))}
                        </span>
                        {translate("highest_load")}
                    </span>
                    <span>
                        <span className="legend-square outlined" />
                        {translate("records")}
                    </span>
                </div>
            </div>
            <div className="heatmap" ref={attachContainer}>
                {/* Drawn once measured, so it never widens the container it is measured from */}
                {containerWidth > 0 && (
                    <svg
                        viewBox={`0 0 ${width} ${height}`}
                        width={width}
                        height={height}
                        onMouseLeave={() => setHover(undefined)}
                    >
                        {months.map(({ idx, date }) => (
                            <text
                                key={idx}
                                // The last months end at the right edge instead of past it
                                x={Math.min(cx(idx), width - MONTH_LABEL_WIDTH)}
                                y={MONTHS_HEIGHT - 5}
                                className="heatmap-label"
                            >
                                {formatShortMonth(seconds(date))}
                            </text>
                        ))}
                        {LABELLED_DAYS.map((weekday) => (
                            <text
                                key={weekday}
                                x={0}
                                y={cy(weekday) + 4}
                                className="heatmap-label"
                            >
                                {formatShortWeekday(
                                    seconds(fullWeek[weekday]!.date),
                                )}
                            </text>
                        ))}
                        {weeks.map((week, w) =>
                            week.map((day, d) => {
                                if (day === null) {
                                    return null;
                                }
                                const { size, color } = cell(day);
                                const record = day.records > 0;
                                const outline =
                                    LEVEL_SIZES[LEVEL_SIZES.length - 1] * ratio;
                                return (
                                    <g
                                        key={`${w}-${d}`}
                                        onMouseMove={(e) => onHover(day, e)}
                                    >
                                        {/* Catches the pointer over the whole cell, however small its square */}
                                        <rect
                                            x={cx(w) - step / 2}
                                            y={cy(d) - step / 2}
                                            width={step}
                                            height={step}
                                            fill="transparent"
                                        />
                                        <rect
                                            x={cx(w) - size / 2}
                                            y={cy(d) - size / 2}
                                            width={size}
                                            height={size}
                                            rx={
                                                size <= REST_SIZE * ratio
                                                    ? 1
                                                    : 2
                                            }
                                            fill={color}
                                        />
                                        {record && (
                                            <rect
                                                x={cx(w) - outline / 2 - 1}
                                                y={cy(d) - outline / 2 - 1}
                                                width={outline + 2}
                                                height={outline + 2}
                                                rx={3}
                                                fill="none"
                                                stroke={RECORD_STROKE}
                                                strokeWidth={
                                                    RECORD_STROKE_WIDTH
                                                }
                                            />
                                        )}
                                    </g>
                                );
                            }),
                        )}
                    </svg>
                )}
                {hover && (
                    <div className="heatmap-tooltip" style={hover.style}>
                        <b>{formatDate(seconds(hover.day.date))}</b>
                        <br />
                        {translate("workout_load") +
                            ": " +
                            formatNumber(hover.day.load, 0)}
                        <br />
                        {translate("records") +
                            ": " +
                            formatNumber(hover.day.records, 0)}
                    </div>
                )}
            </div>
        </>
    );
}
