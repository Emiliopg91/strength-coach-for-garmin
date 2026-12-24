import { ActivityUtils } from "@/utils/ActivityUtils";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { HeatmapDay, heatmapWeeks } from "@/utils/HeatmapUtils";
import { usePickerAdapter } from "@mui/x-date-pickers/hooks";
import { CSSProperties, MouseEvent, useContext, useRef, useState } from "react";
import "@/styles/Home/Home.css";

// Load from which a day takes the brightest level; the levels split it evenly
const LOAD_SCALE_MAX = 100;
// Load levels, lowest first, each with the size and color of its `heat-level-N` class
const LEVELS = [1, 2, 3, 4];
// Distance between the centers of two cells until the width is known
const STEP = 20;
// Left free on each side of a cell, whatever its size
const CELL_MARGIN = 2;
// Room for the labels
const LABELS_WIDTH = 44;
const MONTHS_HEIGHT = 18;
// Room a short month name takes
const MONTH_LABEL_WIDTH = 30;
// Weekdays labelled on the left: every other one from the first
const LABELLED_DAYS = [0, 2, 4];

/// Class of the square of a day with `load`
const heatClass = (load: number) => {
    if (load === 0) {
        return "heat-rest";
    }
    const level = Math.floor((load / LOAD_SCALE_MAX) * LEVELS.length) + 1;
    return `heat-level-${Math.min(LEVELS.length, level)}`;
};

interface HoverState {
    day: HeatmapDay;
    /// Tooltip position within the viewport
    style: CSSProperties;
}

interface HeatmapProps {
    data: [number, number, number, number][][] | undefined;
    /// Called with the formatted date of the day clicked, only for those with activities
    onOpenDay: (date: string) => void;
}

/// Load of each day of the last year, in weeks from left to right, the days with records outlined (gold
/// for a current one, white if all were beaten since), with its legend
export function Heatmap({ data, onOpenDay }: HeatmapProps) {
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

    // Each month with its 1st day in the year, and the week holding that day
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
    // Side of what a cell may draw, which the CSS scales the squares to
    const cellSize = step - 2 * CELL_MARGIN;
    const width = LABELS_WIDTH + weeks.length * step;
    const height = MONTHS_HEIGHT + 7 * step;
    const cx = (week: number) => LABELS_WIDTH + week * step + step / 2;
    const cy = (weekday: number) => MONTHS_HEIGHT + weekday * step + step / 2;
    const weekdayOf = (week: number, date: Date) =>
        weeks[week].findIndex((day) => day?.date === date);
    // Top of the boundary before a month's 1st day: right of its week unless the 1st starts it
    const boundaryTop = (week: number, date: Date) =>
        LABELS_WIDTH + (weekdayOf(week, date) > 0 ? week + 1 : week) * step;
    // Boundary before each month's 1st day: down the left of its week from the 1st's weekday on, and
    // of the next week above it. None before the first week, which has nothing on its left
    const monthLines = months
        .filter(({ idx }) => idx > 0)
        .map(({ idx, date }) => {
            const weekday = weekdayOf(idx, date);
            const left = LABELS_WIDTH + idx * step;
            return `M ${boundaryTop(idx, date)} ${MONTHS_HEIGHT} V ${MONTHS_HEIGHT + weekday * step} H ${left} V ${MONTHS_HEIGHT + 7 * step}`;
        });

    // Placed in the viewport, so the container's overflow never cuts it off
    const onHover = (day: HeatmapDay, event: MouseEvent) => {
        const horizontal =
            event.clientX > window.innerWidth / 2
                ? { right: window.innerWidth - event.clientX }
                : { left: event.clientX };
        setHover({
            day,
            // Always above the pointer
            style: {
                ...horizontal,
                bottom: window.innerHeight - event.clientY,
            },
        });
    };

    return (
        <>
            <div className="home-section-header">
                <h2>{translate("last_12_months")}</h2>
                <div className="home-legend">
                    <span>
                        {translate("rest_day")}
                        <span className="heat-scale">
                            <span className="heat-rest" />
                            {LEVELS.map((level) => (
                                <span
                                    key={level}
                                    className={`heat-level-${level}`}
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
                        style={
                            { "--cell-size": `${cellSize}px` } as CSSProperties
                        }
                        onMouseLeave={() => setHover(undefined)}
                    >
                        {months.map(({ idx, date }) => (
                            <text
                                key={idx}
                                // Starts at the line before the month, never past the right edge
                                x={Math.min(
                                    boundaryTop(idx, date),
                                    width - MONTH_LABEL_WIDTH,
                                )}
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
                                className="heatmap-month-line"
                            />
                        ))}
                        {weeks.map((week, w) =>
                            week.map((day, d) => {
                                if (day === null) {
                                    return null;
                                }
                                return (
                                    <g
                                        key={`${w}-${d}`}
                                        transform={`translate(${cx(w)} ${cy(d)})`}
                                        className={
                                            day.activities > 0
                                                ? "heat-day-link"
                                                : undefined
                                        }
                                        onMouseMove={(e) => onHover(day, e)}
                                        onClick={
                                            day.activities > 0
                                                ? () =>
                                                      onOpenDay(
                                                          formatDate(
                                                              seconds(day.date),
                                                          ),
                                                      )
                                                : undefined
                                        }
                                    >
                                        {/* Catches the pointer over the whole cell, however small its square */}
                                        <rect
                                            className="heat-hit"
                                            x={-step / 2}
                                            y={-step / 2}
                                            width={step}
                                            height={step}
                                        />
                                        <rect
                                            className={`heat-cell ${heatClass(day.load)}`}
                                        />
                                        {day.records + day.beatenRecords >
                                            0 && (
                                            <rect
                                                className={`heat-record ${day.records > 0 ? "" : "beaten"}`}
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
                            (hover.day.activities > 0
                                ? ActivityUtils.measured(hover.day.load, (v) =>
                                      formatNumber(v, 0),
                                  )
                                : formatNumber(0, 0))}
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
