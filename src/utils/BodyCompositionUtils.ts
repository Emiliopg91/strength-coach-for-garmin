import {
    DailyActivity,
    Gender,
    UserData,
    WeightGoal,
    WeightUnit,
} from "@/utils/backend/models";

const DAILY_ACTIVITY_FACTORS: Record<DailyActivity, number> = {
    [DailyActivity.Sedentary]: 1.2,
    [DailyActivity.Light]: 1.35,
    [DailyActivity.Active]: 1.5,
    [DailyActivity.Physical]: 1.7,
};

// Weekly change of each goal, in steps of half a kg, or of a pound with the weight in pounds
const WEIGHT_GOAL_HALVES: Record<WeightGoal, number> = {
    [WeightGoal.LoseHalf]: -1,
    [WeightGoal.LoseQuarter]: -0.5,
    [WeightGoal.LoseEighth]: -0.25,
    [WeightGoal.Maintain]: 0,
    [WeightGoal.GainEighth]: 0.25,
    [WeightGoal.GainQuarter]: 0.5,
    [WeightGoal.GainHalf]: 1,
};

export class BodyCompositionUtils {
    /**
     * Change of the body weight per week aimed at by `goal`, in `unit`: half a kg or a pound,
     * a quarter or an eighth, negative to lose.
     */
    public static weeklyChange(goal: WeightGoal, unit: WeightUnit): number {
        const half = unit == WeightUnit.Pounds ? 1 : 0.5;
        return WEIGHT_GOAL_HALVES[goal] * half;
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
