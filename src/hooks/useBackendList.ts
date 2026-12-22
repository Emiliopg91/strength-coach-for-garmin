import { DependencyList, useEffect, useEffectEvent, useState } from "react";

import { useLoadingTask } from "./useLoadingTask";

// Fetches a list from the backend with the loading overlay, refetching when deps change. Also
// returns whether the list arrived once, to tell an empty list from one still loading
export function useBackendList<T>(
    fetcher: () => Promise<T[]>,
    deps: DependencyList,
) {
    const withLoading = useLoadingTask();
    const [items, setItems] = useState<T[]>([]);
    const [loaded, setLoaded] = useState(false);

    const refresh = () => {
        withLoading(fetcher()).then((list) => {
            setItems(list);
            setLoaded(true);
        });
    };

    const onDepsChange = useEffectEvent(refresh);

    useEffect(() => {
        onDepsChange();
        // deps are forwarded from the caller, like useMemo/useEffect themselves
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, deps);

    return [items, setItems, refresh, loaded] as const;
}
