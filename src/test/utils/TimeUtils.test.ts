import { describe, expect, it } from "vitest";
import { TimeUtils } from "@/utils/TimeUtils";

describe("TimeUtils", () => {
    it("formats seconds as MM:SS", () => {
        expect(TimeUtils.format(45)).toBe("00:45");
        expect(TimeUtils.format(605)).toBe("10:05");
    });

    it("parses MM:SS and bare minutes, dropping what breaks the pattern", () => {
        expect(TimeUtils.parse("1:30")).toBe(90);
        expect(TimeUtils.parse("2")).toBe(120);
        expect(TimeUtils.parse("")).toBe(0);
        expect(TimeUtils.parse("1:75")).toBeNull();
        expect(TimeUtils.parse("a")).toBeNull();
    });
});
