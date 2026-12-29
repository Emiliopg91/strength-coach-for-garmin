import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { BackendClient } from "@/utils/backend/client";
import { BackendListener } from "@/utils/backend/listener";
import { FoodDay } from "@/utils/backend/models";
import { useContext, useEffect, useState } from "react";

/** Time between the refreshes of the meals, that of the rest of the data of Connect. */
const REFRESH_MS = 5 * 60 * 1000;

/**
 * The goals and the meals of the day at `date` with the food logged in Connect, asked each time as they aren't
 * stored: undefined until they arrive, or if they can't be known. Also returns what to call after a change, with the day as
 * it is left, or without it to ask again.
 */
export function useFoodDay(date: number) {
    const { connectUser } = useContext(AppContext);
    const { autoSync } = useContext(I18nSettingsContext).settings;
    const [day, setDay] = useState<FoodDay>();
    const [version, setVersion] = useState(0);

    const reload = () => setVersion((v) => v + 1);
    // The coach may change the food
    useBackendEvent<void>(BackendListener.onDataChanged, reload);

    // Food may be logged outside the app
    useEffect(() => {
        if (!autoSync) {
            return;
        }
        const timer = setInterval(reload, REFRESH_MS);
        return () => clearInterval(timer);
    }, [autoSync]);

    useEffect(() => {
        let current = true;
        if (connectUser != null) {
            BackendClient.getFoodDay(date)
                .catch(() => null)
                .then((found) => {
                    if (current) {
                        setDay(found ?? undefined);
                    }
                });
        }
        return () => {
            current = false;
        };
    }, [date, connectUser, version]);

    const changed = (left?: FoodDay | null) => (left ? setDay(left) : reload());

    return [connectUser != null ? day : undefined, changed] as const;
}
