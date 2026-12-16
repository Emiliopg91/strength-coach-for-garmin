import {
    ActivityListItem,
    BodyMetricListItem,
    DailyActivity,
    Gender,
    UserData,
} from "@/utils/backend/models";

const DAILY_ACTIVITY_FACTORS: Record<DailyActivity, number> = {
    [DailyActivity.Sedentary]: 1.2,
    [DailyActivity.Light]: 1.35,
    [DailyActivity.Active]: 1.5,
    [DailyActivity.Physical]: 1.7,
};

// Most days of activities averaged into the maintenance calories
const MAINTENANCE_DAYS = 28;

// Weekly change of the body weight aimed at, as a fraction of it
const CUT_WEEKLY_RATE = -0.005;
const BULK_WEEKLY_RATE = 0.0025;
const KCAL_PER_KG = 7700;
// Kg around the target weight that count as having reached it
const TARGET_TOLERANCE = 0.5;

export class BodyMetricsUtils {
    /**
     * Calories per day to reach `targetWeight`, in kg, from the average weight of the 7 days up
     * to the newest of `measures`, which come newest first. A cut never goes below the basal
     * rate, and once at the target they are the `maintenance` ones.
     */
    public static target(
        bmr: number,
        maintenance: number,
        measures: BodyMetricListItem[],
        targetWeight: number,
    ): number {
        const since = measures[0].date - 7 * 24 * 60 * 60;
        const week = measures.filter(({ date }) => date > since);
        const weight = week.reduce((sum, m) => sum + m.weight, 0) / week.length;
        if (Math.abs(targetWeight - weight) <= TARGET_TOLERANCE) {
            return maintenance;
        }
        const cutting = targetWeight < weight;
        const rate = cutting ? CUT_WEEKLY_RATE : BULK_WEEKLY_RATE;
        const kcal = maintenance + (weight * rate * KCAL_PER_KG) / 7;
        return cutting ? Math.max(bmr, kcal) : kcal;
    }

    /**
     * Average active calories per day of `activities` at `now`, in ms: over the days recorded
     * since the first one, up to the last 28.
     */
    public static dailyTrainingCalories(
        activities: ActivityListItem[],
        now: number,
    ): number {
        if (activities.length == 0) {
            return 0;
        }
        const day = 24 * 60 * 60;
        const seconds = now / 1000;
        const first = Math.min(...activities.map(({ timestamp }) => timestamp));
        const days = Math.min(
            MAINTENANCE_DAYS,
            Math.max(1, Math.ceil((seconds - first) / day)),
        );
        const total = activities
            .filter(({ timestamp }) => timestamp >= seconds - days * day)
            .reduce((sum, { activeCalories }) => sum + activeCalories, 0);
        return total / days;
    }

    /**
     * Maintenance calories, in kcal per day: the basal rate scaled by how much the user moves
     * training aside, plus the daily calories of the training.
     */
    public static maintenance(
        bmr: number,
        dailyActivity: DailyActivity,
        trainingCalories: number,
    ): number {
        return bmr * DAILY_ACTIVITY_FACTORS[dailyActivity] + trainingCalories;
    }

    /**
     * Basal metabolic rate, in kcal per day: Katch-McArdle with the body fat, Mifflin-St Jeor
     * without it. `date` is when the body was measured, in seconds, for the age.
     * `undefined` if neither formula has the data it needs.
     */
    public static bmr(
        weight: number,
        fatRatio: number,
        date: number,
        { gender, birthDate, height }: UserData,
    ): number | undefined {
        if (weight <= 0) {
            return undefined;
        }
        if (fatRatio > 0) {
            return 370 + 21.6 * weight * (1 - fatRatio / 100);
        }
        if (gender == null || birthDate == null || height == null) {
            return undefined;
        }
        const measured = new Date(date * 1000);
        const [year, month, day] = birthDate.split("-").map(Number);
        const month0 = month - 1;
        const beforeBirthday =
            measured.getMonth() < month0 ||
            (measured.getMonth() == month0 && measured.getDate() < day);
        const age = measured.getFullYear() - year - (beforeBirthday ? 1 : 0);
        const offset = gender == Gender.Male ? 5 : -161;
        return 10 * weight + 6.25 * height - 5 * age + offset;
    }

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
