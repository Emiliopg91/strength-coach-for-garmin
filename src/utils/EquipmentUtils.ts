export class EquipmentUtils {
    /** Heaviest piece of equipment, in either unit: the backend stores up to 655 kg. */
    private static readonly MAX_WEIGHT = 600;
    private static readonly MAX_COUNT = 99;

    /** `weight` to two decimals, as there are plates of 1.25 kg. */
    public static displayWeight(weight: number): number {
        return Math.round(weight * 100) / 100;
    }

    /** Weight typed in `text`, `null` if it isn't a valid one. */
    public static parseWeight(text: string): number | null {
        const weight = EquipmentUtils.displayWeight(Number(text));
        return weight > 0 && weight <= EquipmentUtils.MAX_WEIGHT
            ? weight
            : null;
    }

    /** Whole number of units typed in `text`, `null` if it isn't a valid one. */
    public static parseCount(text: string): number | null {
        const count = Number(text);
        return Number.isInteger(count) &&
            count > 0 &&
            count <= EquipmentUtils.MAX_COUNT
            ? count
            : null;
    }
}
