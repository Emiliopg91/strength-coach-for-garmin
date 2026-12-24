import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { TextField } from "@mui/material";
import { JSX, useContext, useState } from "react";

function normalize(s: string): string {
    return s
        .normalize("NFD")
        .replace(/\p{Diacritic}/gu, "")
        .toLowerCase();
}

export function useFilterList<T>(
    items: T[],
    getTexts: (item: T) => string[],
    initialFilter = "",
): [input: JSX.Element, filtered: T[], filtering: boolean] {
    const [filter, setFilter] = useState(initialFilter);
    const { translate } = useContext(I18nSettingsContext);

    const terms = normalize(filter).split(/\s+/).filter(Boolean);
    const filtered =
        terms.length === 0
            ? items
            : items.filter((e) => {
                  const texts = getTexts(e).map(normalize);
                  return terms.every((t) => texts.some((s) => s.includes(t)));
              });

    const input = (
        <div className="list-filter">
            <TextField
                value={filter}
                helperText={
                    filtered.length === 0
                        ? undefined
                        : filtered.length === 1
                          ? translate("1_entry")
                          : translate("x_entries", [String(filtered.length)])
                }
                placeholder={translate("filter")}
                size="small"
                onChange={(e) => setFilter(e.target.value)}

                variant="standard"
            />
        </div>
    );

    return [input, filtered, terms.length > 0];
}
