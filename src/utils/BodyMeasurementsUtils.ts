import { BodyMeasurementsItem } from "./backend/models";

/** Each measurement of an entry. */
export type MeasurementKey = Exclude<keyof BodyMeasurementsItem, "date">;

/** The measurements in the order they are shown, with their label and the color of their line. */
export const MEASUREMENTS: {
    key: MeasurementKey;
    label: string;
    color: string;
}[] = [
    {
        key: "neck",
        label: "measurement_neck",
        color: "--measurement-neck-color",
    },
    {
        key: "chest",
        label: "measurement_chest",
        color: "--measurement-chest-color",
    },
    {
        key: "waist",
        label: "measurement_waist",
        color: "--measurement-waist-color",
    },
    {
        key: "hips",
        label: "measurement_hips",
        color: "--measurement-hips-color",
    },
    { key: "arm", label: "measurement_arm", color: "--measurement-arm-color" },
    {
        key: "thigh",
        label: "measurement_thigh",
        color: "--measurement-thigh-color",
    },
];

/** Largest measurement accepted, in cm; the backend checks it too. */
export const MAX_MEASUREMENT = 300;

export class BodyMeasurementsUtils {
    /**
     * Change of a measurement, in cm, from the first entry that has it to the last one, given oldest
     * first. `undefined` with less than two.
     */
    public static change(
        entries: BodyMeasurementsItem[],
        key: MeasurementKey,
    ): number | undefined {
        const values = entries
            .map((entry) => entry[key])
            .filter((value) => value != null);
        return values.length < 2
            ? undefined
            : values[values.length - 1] - values[0];
    }

    /** The entry of the local day of `date`, if any. */
    public static entryOf(
        entries: BodyMeasurementsItem[],
        date: Date,
    ): BodyMeasurementsItem | undefined {
        return entries.find(
            (entry) =>
                new Date(entry.date * 1000).toDateString() ==
                date.toDateString(),
        );
    }

    /** Whether the text of a field is a measurement that can be saved. */
    public static isValid(text: string): boolean {
        const value = Number(text);
        return text.trim() != "" && value >= 0.1 && value <= MAX_MEASUREMENT;
    }
}
