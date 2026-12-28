import {
    ActivityListItem,
    BodyCompositionItem,
    NutritionItem,
    UserData,
} from "./backend/models";
import { BodyCompositionUtils } from "./BodyCompositionUtils";

/** The nutrition of a day as listed. */
export type NutritionDay = NutritionItem & {
    /** The calories burned aren't from Connect but estimated, for the whole day even if it isn't over */
    caloriesEstimated: boolean;
};

/** Days listed at least, today included, even without data. */
const LISTED_DAYS = 90;

/** Local midnight of the day of `timestamp`, both in Unix seconds, or of `days` days before it. */
function midnight(timestamp: number, days = 0): number {
    const date = new Date(timestamp * 1000);
    return (
        new Date(
            date.getFullYear(),
            date.getMonth(),
            date.getDate() - days,
        ).getTime() / 1000
    );
}

export class NutritionUtils {
    /** What to know about the calories burned of `day`, if anything. */
    public static note(
        day: NutritionDay,
        translate: (key: string) => string,
    ): string | undefined {
        if (day.caloriesEstimated) return translate("estimated_calories");
        return day.pending && day.caloriesTotal != null
            ? translate("health_day_pending")
            : undefined;
    }

    /**
     * Every day from the first of `items`, and at least the last 90, to the one at `now` (Unix
     * milliseconds), newest first: those missing without data, and those without calories burned from
     * Connect with an estimate, if there is a weight and the data of the user it needs. `items` and
     * `compositions` come newest first, as the backend lists them.
     */
    public static days(
        items: NutritionItem[],
        activities: ActivityListItem[],
        compositions: BodyCompositionItem[],
        user: UserData,
        now: number,
    ): NutritionDay[] {
        const today = midnight(now / 1000);
        const byDate = new Map(
            items.map((item) => [midnight(item.date), item]),
        );
        const training = new Map<number, number>();
        for (const { timestamp, activeCalories } of activities) {
            const date = midnight(timestamp);
            training.set(date, (training.get(date) ?? 0) + activeCalories);
        }
        const first = Math.min(
            midnight(today, LISTED_DAYS - 1),
            ...byDate.keys(),
        );

        const days: NutritionDay[] = [];
        for (let date = today; date >= first; date = midnight(date, 1)) {
            const item = byDate.get(date) ?? {
                date,
                caloriesConsumed: null,
                caloriesActive: null,
                caloriesTotal: null,
                protein: null,
                carbs: null,
                fat: null,
                macrosEntered: false,
                pending: false,
            };
            const burned =
                item.caloriesTotal == null
                    ? NutritionUtils.estimatedCalories(
                          date,
                          training.get(date) ?? 0,
                          compositions,
                          user,
                      )
                    : undefined;
            days.push({
                ...item,
                ...burned,
                caloriesEstimated: burned !== undefined,
                pending: item.pending || date == today,
            });
        }
        return days;
    }

    /**
     * Calories burned on the day at `date` (Unix seconds): the basal rate scaled by how much the user
     * moves, plus `trainingCalories`, the active ones of its activities. With the last weight up to
     * that day, or the first one if they are all later. `undefined` without the data it needs.
     */
    private static estimatedCalories(
        date: number,
        trainingCalories: number,
        compositions: BodyCompositionItem[],
        user: UserData,
    ): { caloriesActive: number; caloriesTotal: number } | undefined {
        const body =
            compositions.find((c) => midnight(c.date) <= date) ??
            compositions.at(-1);
        const bmr =
            body &&
            BodyCompositionUtils.bmr(body.weight, body.fatRatio, date, user);
        if (bmr === undefined) {
            return undefined;
        }
        const caloriesTotal = Math.round(
            BodyCompositionUtils.maintenance(
                bmr,
                user.dailyActivity,
                trainingCalories,
            ),
        );
        // As in Connect, all but those at rest
        return {
            caloriesTotal,
            caloriesActive: caloriesTotal - Math.round(bmr),
        };
    }
}
