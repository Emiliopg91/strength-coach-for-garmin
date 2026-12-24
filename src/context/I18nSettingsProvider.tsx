import { BackendClient } from "@/utils/backend/client";
import {
    DistanceUnit,
    Languages,
    Settings,
    WeightUnit,
} from "@/utils/backend/models";
import { useEffect, useEffectEvent, useState } from "react";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { JSX } from "react/jsx-runtime";
import {
    DEFAULT_SETTINGS,
    I18nSettingsContext,
    KG_TO_LB,
    KM_TO_MI,
} from "./I18nSettingsContext";
import { LocalizationProvider } from "@mui/x-date-pickers/LocalizationProvider";
import { AdapterDateFns } from "@mui/x-date-pickers/AdapterDateFns";
import { enUS, es, type Locale } from "date-fns/locale";
import { differenceInCalendarDays, format, parse } from "date-fns";

// Single source of locale for pickers, dates and numbers (Intl uses locale.code).
// Both locales start the week on Monday
const LOCALES: Record<Languages, Locale> = {
    [Languages.Spanish]: es,
    [Languages.English]: enUS,
};

// "P" is the locale's short date: dd/MM/yyyy (es) or MM/dd/yyyy (en-US)
const DATE_FORMAT = "P";
const TIME_DATE_FORMAT = "HH:mm P";

// Intl.NumberFormat is costly to build, so instances are cached per locale and options
const numberFormatters = new Map<string, Intl.NumberFormat>();

export function I18nSettingsProvider({
    children,
}: {
    children: JSX.Element;
}): JSX.Element {
    const [i18nReady, setI18nReady] = useState(false);
    const withLoading = useLoadingTask();
    const [settings, setSettings] = useState<Settings>(DEFAULT_SETTINGS);
    const [translations, setTranslations] = useState<Record<string, string>>(
        {},
    );

    const updateSettings = (changes: Partial<Settings>) => {
        setSettings((previous) => ({ ...previous, ...changes }));
    };

    const toKm = (value: number) => {
        switch (settings.distanceUnit) {
            case DistanceUnit.Miles:
                return value / KM_TO_MI;
            default:
                return value;
        }
    };

    const fromKm = (km: number) => {
        switch (settings.distanceUnit) {
            case DistanceUnit.Miles:
                return km * KM_TO_MI;
            default:
                return km;
        }
    };

    const toKg = (value: number) => {
        switch (settings.weightUnit) {
            case WeightUnit.Pounds:
                return value / KG_TO_LB;
            default:
                return value;
        }
    };

    const fromKg = (kg: number) => {
        switch (settings.weightUnit) {
            case WeightUnit.Pounds:
                return kg * KG_TO_LB;
            default:
                return kg;
        }
    };

    const getDistanceUnit = () => {
        switch (settings.distanceUnit) {
            case DistanceUnit.Kilometers:
                return "km";
            case DistanceUnit.Miles:
                return "mi";
        }
    };

    const getWeightUnit = () => {
        switch (settings.weightUnit) {
            case WeightUnit.Kilograms:
                return "kg";
            case WeightUnit.Pounds:
                return "lb";
        }
    };

    const locale = LOCALES[settings.language];

    const getNumberFormatter = (options: Intl.NumberFormatOptions) => {
        const key = locale.code + JSON.stringify(options);
        let formatter = numberFormatters.get(key);
        if (!formatter) {
            formatter = new Intl.NumberFormat(locale.code, {
                useGrouping: "always",
                ...options,
            });
            numberFormatters.set(key, formatter);
        }
        return formatter;
    };

    const formatNumber = (
        value: number,
        decimals: number,
        minDecimals = decimals,
    ) =>
        getNumberFormatter({
            minimumFractionDigits: minDecimals,
            maximumFractionDigits: decimals,
        }).format(value);

    const formatPercent = (ratio: number, decimals: number, signed = false) =>
        getNumberFormatter({
            style: "percent",
            minimumFractionDigits: decimals,
            maximumFractionDigits: decimals,
            signDisplay: signed ? "always" : "auto",
        }).format(ratio);

    const formatDuration = (seconds: number) => {
        if (seconds == 0) {
            return "0:00";
        }

        const h = Math.floor(seconds / 3600);
        const m = Math.floor((seconds % 3600) / 60);
        const s = Math.floor(seconds % 60);

        let res: string;
        if (h > 0) {
            res = `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
        } else {
            res = `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
        }

        while (res.startsWith("0") && !res.startsWith("0:")) {
            res = res.slice(1);
        }

        return res;
    };

    const formatDate = (date: number) =>
        format(date * 1000, DATE_FORMAT, { locale });

    const formatTimeDate = (date: number) =>
        format(date * 1000, TIME_DATE_FORMAT, { locale });

    // Spanish day and month names are lowercase
    const capitalize = (text: string) =>
        text.charAt(0).toUpperCase() + text.slice(1);

    const formatWeekday = (date: number) =>
        capitalize(format(date * 1000, "EEEE", { locale }));

    const formatTime = (date: number) =>
        format(date * 1000, "HH:mm", { locale });

    const formatLongDate = (date: number) =>
        new Intl.DateTimeFormat(locale.code, {
            weekday: "long",
            day: "numeric",
            month: "long",
        }).format(date * 1000);

    const formatShortWeekday = (date: number) =>
        capitalize(format(date * 1000, "EEE", { locale }));

    const formatShortMonth = (date: number) =>
        capitalize(format(date * 1000, "LLL", { locale }));

    const formatRelativeDay = (date: number, midSentence = false) => {
        const diff = differenceInCalendarDays(date * 1000, new Date());
        const words: Record<number, string> = {
            [-1]: "yesterday",
            0: "today",
            1: "tomorrow",
        };
        if (words[diff] !== undefined) {
            const word = translate(words[diff]);
            return midSentence ? word.toLocaleLowerCase(locale.code) : word;
        }

        let text: string;
        if (Math.abs(diff) < 7) {
            text = format(date * 1000, "EEEE", { locale });
        } else {
            const sameYear =
                new Date(date * 1000).getFullYear() ===
                new Date().getFullYear();
            text = new Intl.DateTimeFormat(locale.code, {
                day: "numeric",
                month: "long",
                year: sameYear ? undefined : "numeric",
            }).format(date * 1000);
        }
        return midSentence ? text : capitalize(text);
    };

    const formatRelativeDate = (date: number) =>
        Math.abs(differenceInCalendarDays(date * 1000, new Date())) < 7
            ? formatRelativeDay(date)
            : formatDate(date);

    // Standalone month name
    const formatMonth = (date: number) =>
        capitalize(format(date * 1000, "LLLL yyyy", { locale }));

    const parseLocalDateTime = (dateStr: string) => {
        const local = parse(dateStr, TIME_DATE_FORMAT, new Date(), {
            locale,
        });

        // date-fns is lenient (e.g. "9:30"), so require an exact round-trip
        if (
            isNaN(local.getTime()) ||
            format(local, TIME_DATE_FORMAT, { locale }) !== dateStr
        ) {
            throw new Error("Wrong date format");
        }

        return local;
    };

    const translate = (key: string, replacements?: string[]) => {
        if (!translations[key]) {
            return key;
        }

        let translation = translations[key];

        if (replacements) {
            replacements.forEach((r) => {
                translation = translation.replace("{}", r);
            });
        }

        return translation;
    };

    const refreshTranslations = () => {
        withLoading(BackendClient.getTranslations()).then((translations) => {
            setTranslations(Object.freeze(translations));
        });
    };

    const loadSettings = useEffectEvent(() => {
        // Translations are resolved with the backend's language, so both are fetched at once
        Promise.allSettled([
            withLoading(BackendClient.getSettings()).then(setSettings),
            withLoading(BackendClient.getTranslations()).then(setTranslations),
        ]).then(() => {
            setI18nReady(true);
        });
    });

    useEffect(() => {
        loadSettings();
    }, []);

    const value = {
        i18nReady,
        settings,
        updateSettings,
        translate,
        refreshTranslations,
        toKg,
        fromKg,
        toKm,
        fromKm,
        getDistanceUnit,
        getWeightUnit,
        formatDuration,
        formatDate,
        formatTimeDate,
        formatWeekday,
        formatMonth,
        formatTime,
        formatRelativeDay,
        formatRelativeDate,
        formatLongDate,
        formatShortWeekday,
        formatShortMonth,
        parseLocalDateTime,
        formatNumber,
        formatPercent,
    };

    return (
        <I18nSettingsContext.Provider value={value}>
            <LocalizationProvider
                dateAdapter={AdapterDateFns}
                adapterLocale={locale}
            >
                {children}
            </LocalizationProvider>
        </I18nSettingsContext.Provider>
    );
}
