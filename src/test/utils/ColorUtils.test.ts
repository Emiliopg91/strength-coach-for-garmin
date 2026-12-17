import { describe, expect, it } from "vitest";
import { hexToHsl, mixHsl } from "@/utils/ColorUtils";

describe("hexToHsl", () => {
    it("converts primary and gray colors", () => {
        expect(hexToHsl("#ff0000")).toEqual([0, 1, 0.5]);
        expect(hexToHsl("#00ff00")).toEqual([120, 1, 0.5]);
        expect(hexToHsl("#0000ff")).toEqual([240, 1, 0.5]);
        expect(hexToHsl("#808080")).toEqual([0, 0, 128 / 255]);
    });
});

describe("mixHsl", () => {
    it("returns the ends at 0 and 1", () => {
        expect(mixHsl("#ff0000", "#0000ff", 0)).toBe("hsl(0, 100%, 50%)");
        expect(mixHsl("#ff0000", "#0000ff", 1)).toBe("hsl(240, 100%, 50%)");
    });

    it("turns the hue the shortest way round", () => {
        // Red (0) to blue (240) goes back through magenta (300)
        expect(mixHsl("#ff0000", "#0000ff", 0.5)).toBe("hsl(300, 100%, 50%)");
        // Yellow (60) to red (0) goes through orange (30)
        expect(mixHsl("#ffff00", "#ff0000", 0.5)).toBe("hsl(30, 100%, 50%)");
    });

    it("interpolates saturation and lightness", () => {
        expect(mixHsl("#000000", "#ffffff", 0.25)).toBe("hsl(0, 0%, 25%)");
    });
});
