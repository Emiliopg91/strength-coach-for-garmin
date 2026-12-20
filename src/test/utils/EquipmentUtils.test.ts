import { describe, expect, it } from "vitest";
import { EquipmentUtils } from "@/utils/EquipmentUtils";

describe("EquipmentUtils", () => {
    it("keeps two decimals of the weights", () => {
        expect(EquipmentUtils.displayWeight(1.25)).toBe(1.25);
        // 45 lb stored as 20.41 kg
        expect(EquipmentUtils.displayWeight(20.41 * 2.20462)).toBe(45);
        expect(EquipmentUtils.parseWeight("1.25")).toBe(1.25);
        expect(EquipmentUtils.parseWeight("20")).toBe(20);
    });

    it("rejects weights that are empty, not positive or too heavy", () => {
        for (const text of ["", "0", "0.001", "-5", "abc", "601"]) {
            expect(EquipmentUtils.parseWeight(text)).toBeNull();
        }
    });

    it("reads lists of weights, sorted and without repeated ones", () => {
        for (const text of [
            "2.5; 5; 10",
            "10 5 2,5",
            "2.5, 5, 10",
            " 5;2,5;10;5; ",
        ]) {
            expect(EquipmentUtils.parseWeights(text)).toEqual([2.5, 5, 10]);
        }
        const weights = [2.5, 11.25, 20];
        expect(EquipmentUtils.displayWeights(weights)).toBe("2.5; 11.25; 20");
        expect(
            EquipmentUtils.parseWeights(EquipmentUtils.displayWeights(weights)),
        ).toEqual(weights);
    });

    it("rejects lists that are empty or have a wrong weight", () => {
        for (const text of ["", " ; ", "5; 0", "5; abc", "5,10,15", "5; 601"]) {
            expect(EquipmentUtils.parseWeights(text)).toBeNull();
        }
    });

    it("only takes whole units from 1 to 99", () => {
        expect(EquipmentUtils.parseCount("1")).toBe(1);
        expect(EquipmentUtils.parseCount("99")).toBe(99);
        for (const text of ["", "0", "-1", "1.5", "100", "abc"]) {
            expect(EquipmentUtils.parseCount(text)).toBeNull();
        }
    });
});
