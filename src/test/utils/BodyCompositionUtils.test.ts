import { describe, expect, it } from "vitest";
import { BodyCompositionUtils } from "@/utils/BodyCompositionUtils";
import { Gender } from "@/utils/backend/models";

describe("BodyCompositionUtils", () => {
    it("divides the fat-free mass by the square of the height", () => {
        // 80 kg at 20% fat: 64 kg over 1.80 m squared
        expect(BodyCompositionUtils.ffmi(80, 20, 180)).toBeCloseTo(19.75, 2);
    });

    it("takes the basal metabolic rate from the fat-free mass", () => {
        const user = {
            gender: null,
            birthDate: null,
            height: null,
        };
        expect(BodyCompositionUtils.bmr(80, 20, 0, user)).toBeCloseTo(
            1752.4,
            1,
        );
        expect(BodyCompositionUtils.bmr(80, 0, 0, user)).toBeUndefined();
    });

    it("falls back to Mifflin-St Jeor, with the age at the measurement", () => {
        const user = {
            gender: Gender.Male,
            birthDate: "1990-06-15",
            height: 180,
        };
        const at = (day: number) => new Date(2020, 5, day, 12).getTime() / 1000;
        expect(BodyCompositionUtils.bmr(80, 0, at(14), user)).toBe(1785);
        expect(BodyCompositionUtils.bmr(80, 0, at(15), user)).toBe(1780);
    });

    it("adds the training to the basal rate scaled by the movement of the day", () => {
        expect(BodyCompositionUtils.maintenance(2000, 20)).toBeCloseTo(2720, 2);
    });

    it("has none without the height or the body fat", () => {
        expect(BodyCompositionUtils.ffmi(80, 20, null)).toBeUndefined();
        expect(BodyCompositionUtils.ffmi(80, 0, 180)).toBeUndefined();
    });
});
