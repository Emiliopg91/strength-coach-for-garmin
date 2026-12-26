import { DailyActivity, WeightGoal, UserData } from "@/utils/backend/models";
import { createContext } from "react";

export type ExerciseOption = {
    label: string;
    exCat: number;
    exId: number;
    notes: string | null;
    primaryMuscles: string[];
    secondaryMuscles: string[];
    /** Average seconds per repetition, null if never performed. */
    repTime: number | null;
    /** Zones where it uses equipment, so its steps get automatic notes in their workouts. */
    zones: number[];
    // Only filled where steps loaded with a percentage of the 1RM are previewed
    /** Current estimated 1RM, in kg; null without recent loaded sets. */
    oneRm?: number | null;
    /** Weight increment percentage loads are rounded to, in kg. */
    increment?: number;
    // Only filled in the workout editor
    /** Zone of the workout, null without one. */
    zone?: number | null;
    /** Whether the workout generates the notes of its steps. */
    autoNotes?: boolean;
};

interface AppContexType {
    appReady: boolean;
    activitiesVersion: number;
    // Empty until loaded, or if loading failed
    exercisesCatalog: ExerciseOption[];
    reloadCatalog: () => void;
    updateExerciseNotes: (exCat: number, exId: number, notes: string) => void;
    // Translated names, keyed by the Garmin names of the catalog; ids until it loads
    exerciseName: (exCat: number | null, exId: number | null) => string;
    categoryName: (exCat: number) => string;
    connectUser: string | null;
    user: UserData;
    updateUser: (changes: Partial<UserData>) => void;
    progressionsAvailable: boolean;
    setProgressionsAvailable: () => void;
    unsetProgressionsAvailable: () => void;
    /** Enabled workouts with something that can't be loaded with the gym equipment, by id. */
    unloadableWorkouts: ReadonlySet<number>;
    /** To call after changing the workouts, their loads or the equipment. */
    reloadUnloadableWorkouts: () => void;
    /** Whether the macros of some day don't add up to its calories consumed. */
    macrosMismatch: boolean;
    /** To call after changing the macros or downloading the health metrics. */
    reloadMacrosMismatch: () => void;
}

const defaultValue: AppContexType = {
    appReady: false,
    activitiesVersion: 0,
    exercisesCatalog: [],
    reloadCatalog: () => {
        /** */
    },
    updateExerciseNotes: () => {
        /** */
    },
    exerciseName: (exCat, exId) =>
        exCat == null || exId == null ? "" : `${exCat}/${exId}`,
    categoryName: (exCat) => `${exCat}`,
    connectUser: null,
    user: {
        gender: null,
        birthDate: null,
        height: null,
        dailyActivity: DailyActivity.Light,
        weightGoal: WeightGoal.Maintain,
    },
    updateUser: () => {
        /** */
    },
    progressionsAvailable: false,
    setProgressionsAvailable: () => {
        /** */
    },
    unsetProgressionsAvailable: () => {
        /** */
    },
    unloadableWorkouts: new Set(),
    reloadUnloadableWorkouts: () => {
        /** */
    },
    macrosMismatch: false,
    reloadMacrosMismatch: () => {
        /** */
    },
};

export const AppContext = createContext(defaultValue);
