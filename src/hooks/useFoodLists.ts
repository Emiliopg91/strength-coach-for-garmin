import { useBackendEvent } from "@/hooks/useBackendEvent";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { BackendClient } from "@/utils/backend/client";
import { BackendListener } from "@/utils/backend/listener";
import {
    CustomMealSummary,
    Favorites,
    Food,
    FoodMeal,
    FoodPortion,
} from "@/utils/backend/models";
import { FoodUtils } from "@/utils/FoodUtils";
import { useEffect, useState } from "react";

/** The lists of foods to choose from, each one missing until it's known. */
export type FoodLists = {
    favorites?: Favorites;
    custom?: Food[];
    meals?: CustomMealSummary[];
    recipes?: Food[];
};

/**
 * The lists to choose a food from, asked in the background while the `meals` of the day at `date` are seen, so they are
 * ready to log one. Those that can't be known are missing, without notifying it.
 */
export function useFoodLists(date: number, meals: FoodMeal[]) {
    const withLoading = useLoadingTask();
    const [recent, setRecent] = useState<Map<number, Food[]>>();
    const [favorites, setFavorites] = useState<Favorites>();
    const [library, setLibrary] = useState<Omit<FoodLists, "favorites">>({});
    const [favoritesVersion, setFavoritesVersion] = useState(0);
    const [libraryVersion, setLibraryVersion] = useState(0);
    // As texts, not to ask again when the day is refreshed with the same food
    const ids = meals.map((meal) => meal.id).join();
    const logged = meals
        .flatMap((meal) => meal.foods.map((f) => `${f.logId}:${f.quantity}`))
        .join();

    const reloadFavorites = () => setFavoritesVersion((v) => v + 1);
    const reloadLibrary = () => setLibraryVersion((v) => v + 1);
    // The coach may create foods and meals
    useBackendEvent<void>(BackendListener.onDataChanged, reloadLibrary);

    useEffect(() => {
        let current = true;
        const asked = ids.split(",").filter(Boolean).map(Number);
        BackendClient.getRecentFoods(date, asked)
            .then((foods) => {
                if (current) {
                    setRecent(new Map(asked.map((id, i) => [id, foods[i]])));
                }
            })
            .catch(() => console.warn("Could not get the recent foods"));
        return () => {
            current = false;
        };
    }, [date, ids, logged]);

    // Logging a favorite changes the portion it suggests
    useEffect(() => {
        let current = true;
        BackendClient.preloadFavorites()
            .then((found) => {
                if (current) {
                    setFavorites(found ?? undefined);
                }
            })
            .catch(() => console.warn("Could not get the favorites"));
        return () => {
            current = false;
        };
    }, [logged, favoritesVersion]);

    useEffect(() => {
        let current = true;
        BackendClient.preloadFoodLibrary()
            .then(({ custom, meals, recipes }) => {
                if (current) {
                    setLibrary({
                        custom: custom ?? undefined,
                        meals: meals ?? undefined,
                        recipes: recipes ?? undefined,
                    });
                }
            })
            .catch(() => console.warn("Could not get the foods of the user"));
        return () => {
            current = false;
        };
    }, [libraryVersion]);

    const setFavorite = (
        food: Food,
        portion: FoodPortion,
        favorite: boolean,
    ) => {
        withLoading(
            BackendClient.setFavoriteFood(food, portion, favorite),
        ).then(() => {
            setFavorites((known) =>
                FoodUtils.withFavoriteFood(
                    known,
                    { ...food, last: portion },
                    favorite,
                ),
            );
            // Asked again, as a food logged only has the serving it was logged with
            reloadFavorites();
        });
    };

    return {
        recent,
        lists: { favorites, ...library } as FoodLists,
        setFavorite,
        reloadFavorites,
        reloadLibrary,
    };
}
