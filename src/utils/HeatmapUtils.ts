/** A day of the yearly heatmap. */
export interface HeatmapDay {
    date: Date;
    load: number;
    /** Personal records still standing */
    records: number;
    activities: number;
    /** Personal records beaten since */
    beatenRecords: number;
}

/**
 * Days of the last year, today included, split in weeks for the columns of the heatmap.
 *
 * `data` holds the load, current records, activities and beaten records of each day by month and day of
 * the month (`data[month - 1][day - 1]`), each over the last year. Each week holds 7 days from the day `startOfWeek` gives; the days
 * of the first and last weeks out of the year are `null`.
 */
export function heatmapWeeks(
    data: [number, number, number, number][][],
    today: Date,
    startOfWeek: (date: Date) => Date,
): (HeatmapDay | null)[][] {
    const end = new Date(
        today.getFullYear(),
        today.getMonth(),
        today.getDate(),
    );
    // A year back, so the same day of last year (already in today's cell) stays out
    const first = new Date(
        end.getFullYear() - 1,
        end.getMonth(),
        end.getDate() + 1,
    );

    const weeks: (HeatmapDay | null)[][] = [];
    const start = startOfWeek(first);
    // Built from the date parts, so a DST change never shifts a day
    for (let i = 0; ; i++) {
        const date = new Date(
            start.getFullYear(),
            start.getMonth(),
            start.getDate() + i,
        );
        if (date > end && i % 7 === 0) {
            break;
        }
        if (i % 7 === 0) {
            weeks.push([]);
        }
        const inYear = date >= first && date <= end;
        const [load, records, activities, beatenRecords] = inYear
            ? (data[date.getMonth()]?.[date.getDate() - 1] ?? [0, 0, 0, 0])
            : [0, 0, 0, 0];
        weeks[weeks.length - 1].push(
            inYear ? { date, load, records, activities, beatenRecords } : null,
        );
    }
    return weeks;
}

/**
 * Personal records of the days from `from` to `to`, both included, whether they still stand or were
 * beaten since. `data` is that of `heatmapWeeks`, so the days must be within the last year.
 */
export function recordsBetween(
    data: [number, number, number, number][][],
    from: Date,
    to: Date,
): number {
    let total = 0;
    // Built from the date parts, so a DST change never shifts a day
    for (let i = 0; ; i++) {
        const date = new Date(
            from.getFullYear(),
            from.getMonth(),
            from.getDate() + i,
        );
        if (date > to) {
            return total;
        }
        const [, records, , beatenRecords] = data[date.getMonth()]?.[
            date.getDate() - 1
        ] ?? [0, 0, 0, 0];
        total += records + beatenRecords;
    }
}
