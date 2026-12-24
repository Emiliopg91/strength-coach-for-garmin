import { BackendClient } from "@/utils/backend/client";
import { useEffect, useState } from "react";

/**
 * Loads, in kg, that the warm-ups of the exercise resolve to at each percentage of `pcts`, as they
 * depend on the equipment of the zone: null without a 1RM, undefined while unknown. Pass no percentages for
 * the steps that aren't warm-ups.
 */
export function useWarmupLoads(
    exCat: number | null,
    exId: number | null,
    zone: number | null,
    pcts: number[],
): (number | null | undefined)[] {
    const [loads, setLoads] = useState<Map<string, number | null>>(
        () => new Map(),
    );
    const key = (pct: number) => `${exCat}-${exId}-${zone}-${pct}`;
    const asked = pcts.filter((pct) => pct >= 1 && pct <= 100).join(",");

    // Debounced, and only the answer to the latest percentages counts
    useEffect(() => {
        if (exCat == null || exId == null || asked == "") {
            return;
        }
        let current = true;
        const timer = setTimeout(() => {
            const valid = asked.split(",").map(Number);
            BackendClient.getWarmupLoads(exCat, exId, zone, valid)
                .then((answer) => {
                    if (current) {
                        setLoads(
                            new Map(
                                valid.map((pct, idx) => [
                                    `${exCat}-${exId}-${zone}-${pct}`,
                                    answer[idx],
                                ]),
                            ),
                        );
                    }
                })
                .catch(() => console.warn("Could not get the warm-up loads"));
        }, 200);
        return () => {
            current = false;
            clearTimeout(timer);
        };
    }, [exCat, exId, zone, asked]);

    return pcts.map((pct) => loads.get(key(pct)));
}
