import { AppContext } from "@/context/AppContext";
import { useBackendEvent } from "@/hooks/useBackendEvent";
import { BackendClient } from "@/utils/backend/client";
import { BackendListener } from "@/utils/backend/listener";
import { FoodDay } from "@/utils/backend/models";
import { useContext, useEffect, useState } from "react";

/**
 * The goals and the meals of the day at `date` with the food logged in Connect, asked each time as they aren't
 * stored: undefined until they arrive, or if they can't be known. Also returns what to call after a change, with the day as
 * it is left, or without it to ask again.
 */
export function useFoodDay(date: number) {
    const { connectUser } = useContext(AppContext);
    const [day, setDay] = useState<FoodDay>();
    const [version, setVersion] = useState(0);

    const reload = () => setVersion((v) => v + 1);
    // The coach may change the food
    useBackendEvent<void>(BackendListener.onDataChanged, reload);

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
