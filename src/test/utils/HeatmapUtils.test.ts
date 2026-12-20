import { describe, expect, it } from "vitest";
import { startOfWeek } from "date-fns";
import { heatmapWeeks, recordsBetween } from "@/utils/HeatmapUtils";

const mondayStart = (date: Date) => startOfWeek(date, { weekStartsOn: 1 });

/**
 * Load of each day encoded as month * 100 + day, records as 1 on the 1st of each month,
 * activities as the day of the month and beaten records as the month.
 */
const data: [number, number, number, number][][] = Array.from(
    { length: 12 },
    (_, m) =>
        Array.from({ length: 31 }, (_, d): [number, number, number, number] => [
            (m + 1) * 100 + d + 1,
            d === 0 ? 1 : 0,
            d + 1,
            m + 1,
        ]),
);

describe("heatmapWeeks", () => {
    // Tuesday
    const today = new Date(2026, 11, 15, 18, 30);
    const weeks = heatmapWeeks(data, today, mondayStart);
    const days = weeks.flat().filter((d) => d !== null);

    it("covers the year up to today, today included", () => {
        expect(days[0].date).toEqual(new Date(2025, 11, 16));
        expect(days[days.length - 1].date).toEqual(new Date(2026, 11, 15));
        expect(days).toHaveLength(365);
    });

    it("splits the days in whole weeks from the week start", () => {
        expect(weeks.every((w) => w.length === 7)).toBe(true);
        // 2025-12-16 is a Tuesday: its week starts with a day out of the year
        expect(weeks[0][0]).toBeNull();
        expect(weeks[0][1]?.date).toEqual(new Date(2025, 11, 16));
        // Today is a Tuesday: the rest of its week is out of the year
        const last = weeks[weeks.length - 1];
        expect(last[1]?.date).toEqual(new Date(2026, 11, 15));
        expect(last.slice(2).every((d) => d === null)).toBe(true);
    });

    it("takes each day's load, records and activities from its month and day", () => {
        const march1 = days.find(
            (d) => d.date.getTime() === new Date(2026, 2, 1).getTime(),
        );
        expect(march1).toMatchObject({
            load: 301,
            records: 1,
            activities: 1,
            beatenRecords: 3,
        });
    });

    it("skips February 29 on non-leap years", () => {
        expect(
            days.some((d) => d.date.getMonth() === 1 && d.date.getDate() > 28),
        ).toBe(false);
    });
});

describe("recordsBetween", () => {
    it("adds the current and beaten records of a single day", () => {
        const day = new Date(2026, 11, 1, 18, 30);
        expect(recordsBetween(data, day, day)).toBe(13);
    });

    it("includes both ends and crosses months", () => {
        // Nov 30: 11 beaten; Dec 1: 1 current + 12 beaten; Dec 2: 12 beaten
        expect(
            recordsBetween(data, new Date(2026, 10, 30), new Date(2026, 11, 2)),
        ).toBe(36);
    });
});
