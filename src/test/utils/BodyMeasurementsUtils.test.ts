import { describe, expect, it } from "vitest";
import { BodyMeasurementsUtils } from "@/utils/BodyMeasurementsUtils";
import { BodyMeasurementsItem } from "@/utils/backend/models";

const entry = (
    overrides: Partial<BodyMeasurementsItem>,
): BodyMeasurementsItem => ({
    date: 0,
    neck: null,
    chest: null,
    waist: null,
    hips: null,
    arm: null,
    thigh: null,
    ...overrides,
});

describe("BodyMeasurementsUtils", () => {
    it("gives the change between the first and last entries with the measurement", () => {
        const entries = [
            entry({ chest: 100 }),
            entry({ waist: 84 }),
            entry({ waist: 85, chest: 101 }),
            entry({ waist: 82 }),
            entry({ arm: 38 }),
        ];
        expect(BodyMeasurementsUtils.change(entries, "waist")).toBe(-2);
        expect(BodyMeasurementsUtils.change(entries, "chest")).toBe(1);
        expect(BodyMeasurementsUtils.change(entries, "arm")).toBeUndefined();
        expect(BodyMeasurementsUtils.change(entries, "hips")).toBeUndefined();
    });

    it("finds the entry of a day at any time of it", () => {
        const day = entry({ date: new Date(2026, 11, 23).getTime() / 1000 });
        const find = (date: Date) => BodyMeasurementsUtils.entryOf([day], date);
        expect(find(new Date(2026, 11, 23, 23, 59))).toBe(day);
        expect(find(new Date(2026, 11, 24))).toBeUndefined();
        expect(find(new Date(2026, 11, 22, 23, 59))).toBeUndefined();
    });

    it("accepts only measurements in range", () => {
        expect(
            ["0.1", "82.5", "300"].every(BodyMeasurementsUtils.isValid),
        ).toBe(true);
        expect(
            ["", " ", "0", "-3", "301", "a"].some(
                BodyMeasurementsUtils.isValid,
            ),
        ).toBe(false);
    });
});
