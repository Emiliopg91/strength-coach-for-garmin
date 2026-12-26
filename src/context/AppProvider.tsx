import { BackendClient } from "@/utils/backend/client";
import { BackendListener } from "@/utils/backend/listener";
import {
    AppEnvironment,
    CatalogExercise,
    DailyActivity,
    WeightGoal,
    UserData,
} from "@/utils/backend/models";
import { useContext, useEffect, useEffectEvent, useState } from "react";
import { JSX } from "react/jsx-runtime";
import { AppContext, ExerciseOption } from "./AppContext";
import { I18nSettingsContext } from "./I18nSettingsContext";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { HealthUtils } from "@/utils/HealthUtils";

export function AppProvider({
    children,
    notifyBackend = true,
}: {
    children: JSX.Element;
    notifyBackend?: boolean;
}): JSX.Element {
    const { i18nReady, translate } = useContext(I18nSettingsContext);
    const [connectUser, setConnectUser] = useState<string | null>(null);
    const [user, setUser] = useState<UserData>({
        gender: null,
        birthDate: null,
        height: null,
        dailyActivity: DailyActivity.Light,
        weightGoal: WeightGoal.Maintain,
    });
    const [userLoaded, setUserLoaded] = useState(false);
    const [backendNotified, setBackendNotified] = useState(false);
    const [activitiesVersion, setActivitiesVersion] = useState(0);
    const [progressionsAvailable, setProgressionsAvailableVal] =
        useState(false);
    const [unloadableWorkouts, setUnloadableWorkouts] = useState<
        ReadonlySet<number>
    >(() => new Set());
    const [macrosMismatch, setMacrosMismatch] = useState(false);
    const [rawCatalog, setRawCatalog] = useState<
        Record<number, CatalogExercise[]>
    >({});
    // Keyed by "<exCat>-<exId>"; only exercises with non-empty notes
    const [exerciseNotes, setExerciseNotes] = useState<Map<string, string>>(
        () => new Map(),
    );
    const withLoading = useLoadingTask();

    const unsetProgressionsAvailable = () => {
        setProgressionsAvailableVal(false);
    };

    const setProgressionsAvailable = () => {
        setProgressionsAvailableVal(true);
    };

    const updateExerciseNotes = (
        exCat: number,
        exId: number,
        notes: string,
    ) => {
        setExerciseNotes((previous) => {
            const next = new Map(previous);
            if (notes) next.set(`${exCat}-${exId}`, notes);
            else next.delete(`${exCat}-${exId}`);
            return next;
        });
    };

    const updateUser = (changes: Partial<UserData>) => {
        setUser((previous) => ({ ...previous, ...changes }));
    };

    const loadUser = useEffectEvent(() => {
        BackendClient.getUser()
            .then(setUser)
            .catch(() => console.warn("Could not load user data"))
            .finally(() => setUserLoaded(true));
    });

    const reloadCatalog = () => {
        BackendClient.getExercisesCatalog()
            .then(setRawCatalog)
            .catch(() => console.warn("Could not load exercises catalog"));
    };

    const loadCatalog = useEffectEvent(reloadCatalog);

    const reloadUnloadableWorkouts = () => {
        BackendClient.getUnloadableWorkouts()
            .then((ids) => setUnloadableWorkouts(new Set(ids)))
            .catch(() =>
                console.warn("Could not get the workouts that can't be loaded"),
            );
    };

    const loadUnloadableWorkouts = useEffectEvent(reloadUnloadableWorkouts);

    const reloadMacrosMismatch = () => {
        BackendClient.getDailyHealth()
            .then((days) =>
                setMacrosMismatch(days.some(HealthUtils.macrosMismatch)),
            )
            .catch(() => console.warn("Could not check the macros"));
    };

    const loadMacrosMismatch = useEffectEvent(reloadMacrosMismatch);

    const loadBackendData = useEffectEvent(() => {
        // Nothing here is needed to use the app; it fills in without the overlay
        loadCatalog();
        loadUser();
        loadUnloadableWorkouts();
        loadMacrosMismatch();

        BackendClient.getEnvironment().then((env) => {
            if (env != AppEnvironment.Debug) {
                document.addEventListener("contextmenu", (e) => {
                    e.preventDefault();
                });
            }
        });

        BackendClient.getExercises()
            .then((data) => {
                const notes = new Map<string, string>();
                for (const e of data) {
                    if (e.notes) notes.set(`${e.category}-${e.id}`, e.notes);
                }
                setExerciseNotes(notes);
            })
            .catch(() => console.warn("Could not load exercises notes"));

        BackendClient.connectLoggedUser()
            .then(setConnectUser)
            .catch(() => console.warn("Could not get Garmin Connect user"));

        BackendClient.availableAnyProgressionSuggestions()
            .then(setProgressionsAvailableVal)
            .catch(() => console.warn("Could not get exercise progressions"));
    });

    const notifyFrontendReady = useEffectEvent(() => {
        withLoading(BackendClient.notifyFrontendReady()).then(() => {
            setBackendNotified(true);
        });
    });

    useEffect(() => {
        const unregisterActivitiesAdded = BackendListener.onActivitiesAdded(
            () => {
                setActivitiesVersion((previous) => previous + 1);
            },
        );
        const unregisterProgressionAvailable =
            BackendListener.onProgressionsAvailable((val) => {
                setProgressionsAvailableVal(val);
                // Sent whenever the recorded sets change, and with them the time per rep and the
                // loads set as a percentage of the 1RM
                loadCatalog();
                loadUnloadableWorkouts();
            });
        // The assistant or another MCP client changed the data
        const unregisterDataChanged = BackendListener.onDataChanged(() => {
            setActivitiesVersion((previous) => previous + 1);
            loadUnloadableWorkouts();
            loadMacrosMismatch();
        });
        const unregisterHealthAdded =
            BackendListener.onDailyHealthAdded(loadMacrosMismatch);
        const unregisterWorkoutSteps = BackendListener.onAddedWorkoutSteps(
            loadUnloadableWorkouts,
        );
        // An import or Connect may fill what the user hadn't set
        const unregisterUserChanged = BackendListener.onUserChanged(loadUser);
        const unregisterConnectLogged =
            BackendListener.onConnectLogged(setConnectUser);

        loadBackendData();

        return () => {
            unregisterActivitiesAdded();
            unregisterDataChanged();
            unregisterHealthAdded();
            unregisterWorkoutSteps();
            unregisterConnectLogged();
            unregisterUserChanged();
            unregisterProgressionAvailable();
        };
    }, []);

    // The backend is notified once the i18n provider has loaded
    useEffect(() => {
        if (notifyBackend && i18nReady) {
            notifyFrontendReady();
        }
    }, [notifyBackend, i18nReady]);

    const appReady = i18nReady && (!notifyBackend || backendNotified);

    const exerciseName = (exCat: number | null, exId: number | null) => {
        if (exCat == null || exId == null) {
            return "";
        }
        return translate(`exercise_${exCat}_${exId}`);
    };

    const categoryName = (exCat: number) => {
        return translate(`category_${exCat}`);
    };

    const exercisesCatalog: ExerciseOption[] = [];
    for (const [cat, exercises] of Object.entries(rawCatalog)) {
        const exCat = Number(cat);
        for (const {
            id: exId,
            primaryMuscles,
            secondaryMuscles,
            repTime,
            zones,
        } of exercises) {
            exercisesCatalog.push({
                exCat,
                exId,
                label: exerciseName(exCat, exId),
                notes: exerciseNotes.get(`${exCat}-${exId}`) ?? null,
                primaryMuscles,
                secondaryMuscles,
                repTime,
                zones,
            });
        }
    }
    exercisesCatalog.sort((a, b) => a.label.localeCompare(b.label));

    const value = {
        appReady,
        activitiesVersion,
        exercisesCatalog,
        reloadCatalog,
        updateExerciseNotes,
        exerciseName,
        categoryName,
        connectUser,
        user,
        updateUser,
        progressionsAvailable,
        unsetProgressionsAvailable,
        setProgressionsAvailable,
        unloadableWorkouts,
        reloadUnloadableWorkouts,
        macrosMismatch,
        reloadMacrosMismatch,
    };

    // Children wait for the user, as the printable windows draw their body right away
    return (
        <AppContext.Provider value={value}>
            {userLoaded && children}
        </AppContext.Provider>
    );
}
