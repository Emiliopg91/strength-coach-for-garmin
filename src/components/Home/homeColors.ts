import { LoadZone } from "@/utils/ActivityUtils";

/** Load line and dots of each zone, and the legend that names them. */
export const ZONE_COLORS: Record<LoadZone, string> = {
    above: "#ef6c57",
    optimal: "#5cc58a",
    below: "#6b8fe8",
};

/** Optimal range band behind the load line. */
export const BAND_COLOR = "rgba(92, 153, 197, 0.16)";

/** Muscle map blues of the fewest sets per week and of the most before nearing the limit. */
export const MUSCLE_BLUE_LOW = "#224862";
export const MUSCLE_BLUE_HIGH = "#5c99c5";

/** Blue levels of the year heatmap, from the lowest load to the highest. */
export const HEATMAP_LEVELS = ["#2c4659", "#356282", "#417ba4", "#5d9ac6"];

/** Muscles close to the weekly sets limit, from where they turn towards the excess color. */
export const NEAR_LIMIT_COLOR = "#e8d44d";

/** Muscles past the weekly sets limit, however far. */
export const EXCESS_COLOR = "#ef5350";
