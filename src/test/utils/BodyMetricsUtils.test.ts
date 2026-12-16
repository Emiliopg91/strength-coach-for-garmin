import { describe, expect, it } from "vitest";
import { BodyMetricsUtils } from "@/utils/BodyMetricsUtils";

describe("BodyMetricsUtils", () => {
    it("divides the fat-free mass by the square of the height", () => {
        // 80 kg at 20% fat: 64 kg over 1.80 m squared
        expect(BodyMetricsUtils.ffmi(80, 20, 180)).toBeCloseTo(19.75, 2);
    });

    it("has none without the height or the body fat", () => {
        expect(BodyMetricsUtils.ffmi(80, 20, null)).toBeUndefined();
        expect(BodyMetricsUtils.ffmi(80, 0, 180)).toBeUndefined();
    });
});
