import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { HeatmapDay, heatmapWeeks } from "@/utils/HeatmapUtils";
import { usePickerAdapter } from "@mui/x-date-pickers/hooks";
import { CSSProperties, MouseEvent, useContext, useRef, useState } from "react";
import { HEATMAP_LEVELS } from "../homeColors";
import "@/styles/Home/Home.css";

// Load from which a day takes the brightest level; the levels split it evenly
const LOAD_SCALE_MAX = 100;
// Side of each level's square, lowest first, and of the dot of the rest days
const LEVEL_SIZES = [9, 12, 15, 17];
const REST_SIZE = 3;
const REST_COLOR = "#ffffff20";
// Days with a current record, and those whose records were all beaten since
const RECORD_STROKE = "gold";
const BEATEN_RECORD_STROKE = "white";
const RECORD_STROKE_WIDTH = 2.5;
const MONTH_LINE_COLOR = "#ffffff70";
// Distance between the centers of two cells in the full design, which the cells scale with when the
// width gives them another one, and room for the labels, which keep their size
const STEP = 20;
const LABELS_WIDTH = 44;
const MONTHS_HEIGHT = 18;
// Room a short month name takes
const MONTH_LABEL_WIDTH = 30;
// Weekdays labelled on the left: every other one from the first
const LABELLED_DAYS = [0, 2, 4];
const TOOLTIP_OFFSET = 12;

const loadLevel = (load: number) =>
    Math.min(
        HEATMAP_LEVELS.length - 1,
        Math.floor((load / LOAD_SCALE_MAX) * HEATMAP_LEVELS.length),
    );

interface HoverState {
    day: HeatmapDay;
    /// Tooltip position within the viewport
    style: CSSProperties;
}

interface HeatmapProps {
    data: [number, number, number, number][][] | undefined;
}

/// Load of each day of the last year, in weeks from left to right, the days with records outlined (gold
/// for a current one, white if all were beaten since), with its legend
export function Heatmap({ data }: HeatmapProps) {
    const {
        translate,
        formatDate,
        formatWeekday,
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

    // Each month with its 1st day in the year, from the week holding that day to its last one
    const months = weeks.flatMap((week, idx) => {
        const first = week.find(
            (day) => day !== null && day.date.getDate() === 1,
        );
        if (!first) {
            return [];
        }
        let last = idx;
        while (
            weeks[last + 1]?.some(
                (day) => day?.date.getMonth() === first.date.getMonth(),
            )
        ) {
            last++;
        }
        return [{ idx, last, date: first.date }];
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
    // Boundary before each month's 1st day: down the left of its week from the 1st's weekday on, and
    // of the next week above it. None before the first week, which has nothing on its left
    const monthLines = months
        .filter(({ idx }) => idx > 0)
        .map(({ idx, date }) => {
            const weekday = weeks[idx].findIndex((day) => day?.date === date);
            const left = LABELS_WIDTH + idx * step;
            return `M ${left + (weekday > 0 ? step : 0)} ${MONTHS_HEIGHT} V ${MONTHS_HEIGHT + weekday * step} H ${left} V ${MONTHS_HEIGHT + 7 * step}`;
        });

    // Placed in the viewport, so the container's overflow never cuts it off
    const onHover = (day: HeatmapDay, event: MouseEvent) => {
        const horizontal =
            event.clientX > window.innerWidth / 2
                ? { right: window.innerWidth - event.clientX + TOOLTIP_OFFSET }
                : { left: event.clientX + TOOLTIP_OFFSET };
        setHover({
            day,
            // Always above the pointer
            style: {
                ...horizontal,
                bottom: window.innerHeight - event.clientY + TOOLTIP_OFFSET,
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
            color: HEATMAP_LEVELS[level],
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
                            {HEATMAP_LEVELS.map((color, idx) => (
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
                        {months.map(({ idx, last, date }) => (
                            <text
                                key={idx}
                                // Centered over the month's weeks, never past the right edge
                                x={Math.min(
                                    (cx(idx) + cx(last)) / 2,
                                    width - MONTH_LABEL_WIDTH / 2,
                                )}
                                textAnchor="middle"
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
                        {monthLines.map((d) => (
                            <path
                                key={d}
                                d={d}
                                fill="none"
                                stroke={MONTH_LINE_COLOR}
                                strokeWidth={1}
                            />
                        ))}
                        {weeks.map((week, w) =>
                            week.map((day, d) => {
                                if (day === null) {
                                    return null;
                                }
                                const { size, color } = cell(day);
                                const recordStroke =
                                    day.records > 0
                                        ? RECORD_STROKE
                                        : day.beatenRecords > 0
                                          ? BEATEN_RECORD_STROKE
                                          : undefined;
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
                                        {recordStroke && (
                                            <rect
                                                x={cx(w) - outline / 2 - 1}
                                                y={cy(d) - outline / 2 - 1}
                                                width={outline + 2}
                                                height={outline + 2}
                                                rx={3}
                                                fill="none"
                                                stroke={recordStroke}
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
                        <b>
                            {`${formatWeekday(seconds(hover.day.date))}, ${formatDate(seconds(hover.day.date))}`}
                        </b>
                        <br />
                        {translate("activities") +
                            ": " +
                            formatNumber(hover.day.activities, 0)}
                        <br />
                        {translate("workout_load") +
                            ": " +
                            formatNumber(hover.day.load, 0)}
                        <br />
                        {translate("records") +
                            ": " +
                            formatNumber(
                                hover.day.records + hover.day.beatenRecords,
                                0,
                            )}
                    </div>
                )}
            </div>
        </>
    );
}
