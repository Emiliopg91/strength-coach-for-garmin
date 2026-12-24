import { ChartUtils } from "@/utils/ChartUtils";
import { describe, expect, it } from "vitest";

const seconds = (year: number, month: number, day: number) =>
    new Date(year, month - 1, day).getTime() / 1000;

describe("ChartUtils.monthTicks", () => {
    it("gives the starts of month within the range", () => {
        expect(
            ChartUtils.monthTicks(seconds(2026, 11, 15), seconds(2027, 1, 20)),
        ).toEqual([seconds(2026, 12, 1), seconds(2027, 1, 1)]);
    });

    it("includes the ends of the range", () => {
        expect(
            ChartUtils.monthTicks(seconds(2026, 3, 1), seconds(2026, 4, 1)),
        ).toEqual([seconds(2026, 3, 1), seconds(2026, 4, 1)]);
    });

    it("skips months evenly past the maximum", () => {
        const ticks = ChartUtils.monthTicks(
            seconds(2024, 1, 1),
            seconds(2025, 12, 31),
            8,
        );
        expect(ticks).toHaveLength(8);
        expect(ticks[1]).toBe(seconds(2024, 4, 1));
    });

    it("gives none within a month", () => {
        expect(
            ChartUtils.monthTicks(seconds(2026, 5, 2), seconds(2026, 5, 20)),
        ).toEqual([]);
    });
});
