import { DependencyList, useEffect, useEffectEvent, useState } from "react";

import { useLoadingTask } from "./useLoadingTask";

// Fetches a list from the backend with the loading overlay. Once loaded, it's refetched without the
// overlay when deps change, as that comes from the background (a sync, the assistant). Also returns
// whether the list arrived once, to tell an empty list from one still loading, and a refresh without
// the overlay for the background events
export function useBackendList<T>(
    fetcher: () => Promise<T[]>,
    deps: DependencyList,
) {
    const withLoading = useLoadingTask();
    const [items, setItems] = useState<T[]>([]);
    const [loaded, setLoaded] = useState(false);

    const refreshQuietly = () =>
        fetcher().then((list) => {
            setItems(list);
            setLoaded(true);
        });

    const refresh = () => {
        withLoading(refreshQuietly());
    };

    const onDepsChange = useEffectEvent(() => {
        if (loaded) {
            refreshQuietly();
        } else {
            refresh();
        }
    });

    useEffect(() => {
        onDepsChange();
        // deps are forwarded from the caller, like useMemo/useEffect themselves
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, deps);

    return [items, setItems, refresh, loaded, refreshQuietly] as const;
}
