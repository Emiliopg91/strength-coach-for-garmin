import { Gender, UserData } from "@/utils/backend/models";

// On foot at times through the day
const DAILY_ACTIVITY_FACTOR = 1.35;

export class BodyCompositionUtils {
    /**
     * Maintenance calories, in kcal per day: the basal rate scaled by the movement of a
     * usual day, training aside, plus the daily calories of the training.
     */
    public static maintenance(bmr: number, trainingCalories: number): number {
        return bmr * DAILY_ACTIVITY_FACTOR + trainingCalories;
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
