import {
    DistanceUnit,
    Languages,
    Settings,
    WeightUnit,
} from "@/utils/backend/models";
import { createContext } from "react";

export const KG_TO_LB = 2.20462;
export const KM_TO_MI = 0.621371;

export const DEFAULT_SETTINGS: Settings = {
    distanceUnit: DistanceUnit.Kilometers,
    weightUnit: WeightUnit.Kilograms,
    syncOnStart: false,
    autoSync: true,
    language: Languages.English,
};

interface I18nSettingsContextType {
    i18nReady: boolean;
    settings: Settings;
    updateSettings: (changes: Partial<Settings>) => void;
    translate: (key: string, replacements?: string[]) => string;
    refreshTranslations: () => void;
    fromKg: (kg: number) => number;
    toKg: (value: number) => number;
    fromKm: (km: number) => number;
    toKm: (value: number) => number;
    getDistanceUnit: () => string;
    getWeightUnit: () => string;
    formatDuration: (seconds: number) => string;
    formatDate: (date: number) => string;
    formatTimeDate: (date: number) => string;
    formatWeekday: (date: number) => string;
    /** Month and year of `date` (seconds), e.g. "Noviembre 2026". */
    formatMonth: (date: number) => string;
    /** Hour and minutes of `date` (seconds), e.g. "18:09". */
    formatTime: (date: number) => string;
    /**
     * Day of `date` (seconds) relative to today: today, yesterday or tomorrow, its weekday within a
     * week, else its day and month. Capitalized unless `midSentence`.
     */
    formatRelativeDay: (date: number, midSentence?: boolean) => string;
    /** As `formatRelativeDay`, capitalized, but with the short date from a week on. */
    formatRelativeDate: (date: number) => string;
    /** Weekday, day and month of `date` (seconds), as the locale writes them, e.g. "Wednesday, December 16". */
    formatLongDate: (date: number) => string;
    /** Short weekday of `date` (seconds), e.g. "Mon". */
    formatShortWeekday: (date: number) => string;
    /** Short month of `date` (seconds), e.g. "Dec". */
    formatShortMonth: (date: number) => string;
    parseLocalDateTime: (dateStr: string) => Date;
    /** With `decimals` decimals, or from `minDecimals` on leaving out the zeros at the end. */
    formatNumber: (
        value: number,
        decimals: number,
        minDecimals?: number,
    ) => string;
    formatPercent: (
        ratio: number,
        decimals: number,
        signed?: boolean,
    ) => string;
}

const defaultValue: I18nSettingsContextType = {
    i18nReady: false,
    settings: DEFAULT_SETTINGS,
    updateSettings: () => {
        /* empty */
    },
    translate: () => {
        return "";
    },
    refreshTranslations: () => {
        /* empty */
    },
    fromKg: (kg: number) => {
        return kg;
    },
    toKg: (value: number) => {
        return value;
    },
    fromKm: (km: number) => {
        return km;
    },
    toKm: (value: number) => {
        return value;
    },
    getDistanceUnit: () => {
        return "";
    },
    getWeightUnit: () => {
        return "";
    },
    formatDuration: () => {
        return "";
    },
    formatDate: () => {
        return "";
    },
    formatTimeDate: () => {
        return "";
    },
    formatWeekday: () => {
        return "";
    },
    formatMonth: () => {
        return "";
    },
    formatTime: () => {
        return "";
    },
    formatRelativeDay: () => {
        return "";
    },
    formatRelativeDate: () => {
        return "";
    },
    formatLongDate: () => {
        return "";
    },
    formatShortWeekday: () => {
        return "";
    },
    formatShortMonth: () => {
        return "";
    },
    parseLocalDateTime: () => {
        return new Date();
    },
    formatNumber: (value: number, decimals: number) => {
        return value.toFixed(decimals);
    },
    formatPercent: (ratio: number, decimals: number) => {
        return `${(ratio * 100).toFixed(decimals)}%`;
    },
};

export const I18nSettingsContext = createContext(defaultValue);
