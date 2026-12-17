import { LoadZone } from "@/utils/ActivityUtils";

/** Load line and dots of each zone, and the legend that names them. */
export const ZONE_COLORS: Record<LoadZone, string> = {
    above: "#ef6c57",
    optimal: "#5cc58a",
    below: "#6b8fe8",
};

/** Optimal range band behind the load line. */
export const BAND_COLOR = "rgba(92, 197, 138, 0.16)";

/** Green levels from the lowest to the highest, shared by the muscle map and the year heatmap. */
export const GREEN_LEVELS = ["#2f5e45", "#3f8f60", "#5cc58a", "#b9f0cc"];

/** Muscles close to the weekly sets limit. */
export const NEAR_LIMIT_COLOR = "#e8d44d";

/** Muscles past the weekly sets limit, however far. */
export const EXCESS_COLOR = "#ef5350";
