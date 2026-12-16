export class BodyMetricsUtils {
    /**
     * Fat-free mass index: the kg of body weight that aren't fat per square meter of height.
     * `undefined` without the height, in cm, or the body fat, in %.
     */
    public static ffmi(
        weight: number,
        fatRatio: number,
        height: number | null,
    ): number | undefined {
        if (height == null || height <= 0 || fatRatio <= 0) {
            return undefined;
        }
        const meters = height / 100;
        return (weight * (1 - fatRatio / 100)) / (meters * meters);
    }
}
