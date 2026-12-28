import { AppContext } from "@/context/AppContext";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import {
    JSX,
    lazy,
    startTransition,
    Suspense,
    useContext,
    useEffect,
    useEffectEvent,
    useState,
} from "react";
import { BackendClient } from "@/utils/backend/client";
import { NavBar, NavBarItem } from "../NavBar/NavBar";
import "@/styles/app.css";
import { Tabs } from "@/models/tabs";
import { Loading } from "../Loading/Loading";
import { Home } from "../Home/Home";
import PriorityHighIcon from "@mui/icons-material/PriorityHigh";
import { PromptDialog } from "../Dialogs/PromptDialog";
import FitnessCenterIcon from "@mui/icons-material/FitnessCenter";
import WatchIcon from "@mui/icons-material/Watch";
import PersonIcon from "@mui/icons-material/Person";
import HelpOutlinedIcon from "@mui/icons-material/HelpOutlined";
import AutoAwesomeIcon from "@mui/icons-material/AutoAwesome";
import { Assistant } from "../Assistant/Assistant";
import { AiProviderInfo, HelpPage } from "@/utils/backend/models";
import { AssistantContext } from "@/context/AssistantContext";
import {
    initialConversations,
    openConversationAbout,
} from "@/utils/AssistantConversations";

// Only Home is bundled eagerly; the rest is fetched in background once Home is shown
const loadActivitiesList = () => import("../Activities/ActivityList");
const loadExercisesList = () => import("../Exercises/ExercisesList");
const loadBodyCompositionList = () =>
    import("../BodyComposition/BodyCompositionList");
const loadBodyMeasurementsList = () =>
    import("../BodyMeasurements/BodyMeasurementsList");
const loadHealthList = () => import("../Health/HealthList");
const loadNutritionList = () => import("../Nutrition/NutritionList");
const loadWorkoutsList = () => import("../Workouts/WorkoutList");
const loadEquipment = () => import("../Equipment/Equipment");
const loadDevices = () => import("../Devices/Devices");
const loadProfiles = () => import("../Profiles/Profiles");

const ActivitiesList = lazy(() =>
    loadActivitiesList().then((m) => ({ default: m.ActivitiesList })),
);
const ExercisesList = lazy(() =>
    loadExercisesList().then((m) => ({ default: m.ExercisesList })),
);
const BodyCompositionList = lazy(() =>
    loadBodyCompositionList().then((m) => ({ default: m.BodyCompositionList })),
);
const BodyMeasurementsList = lazy(() =>
    loadBodyMeasurementsList().then((m) => ({
        default: m.BodyMeasurementsList,
    })),
);
const HealthList = lazy(() =>
    loadHealthList().then((m) => ({ default: m.HealthList })),
);
const NutritionList = lazy(() =>
    loadNutritionList().then((m) => ({ default: m.NutritionList })),
);
const WorkoutsList = lazy(() =>
    loadWorkoutsList().then((m) => ({ default: m.WorkoutsList })),
);
const Equipment = lazy(() =>
    loadEquipment().then((m) => ({ default: m.Equipment })),
);
const Devices = lazy(() => loadDevices().then((m) => ({ default: m.Devices })));
const Profiles = lazy(() =>
    loadProfiles().then((m) => ({ default: m.Profiles })),
);

/** Page of the wiki about each tab. */
const HELP_PAGES: Record<Tabs, HelpPage> = {
    [Tabs.HOME]: HelpPage.Home,
    [Tabs.ACTIVITIES]: HelpPage.Activities,
    [Tabs.WORKOUTS]: HelpPage.Workouts,
    [Tabs.EXERCISES]: HelpPage.Exercises,
    [Tabs.BODY_COMPOSITION]: HelpPage.BodyComposition,
    [Tabs.BODY_MEASUREMENTS]: HelpPage.BodyMeasurements,
    [Tabs.HEALTH]: HelpPage.Health,
    [Tabs.NUTRITION]: HelpPage.Nutrition,
};

export function App(): JSX.Element {
    const { appReady, progressionsAvailable, unloadableWorkouts, connectUser } =
        useContext(AppContext);
    const { translate } = useContext(I18nSettingsContext);

    const [equipmentOpened, setEquipmentOpened] = useState(false);
    const [devicesOpened, setDevicesOpened] = useState(false);
    const [profilesOpened, setProfilesOpened] = useState(false);
    const [tab, setTabState] = useState(Tabs.HOME);
    // Filter the activities open with: the day picked in the heatmap, none from the navigation bar
    const [activitiesFilter, setActivitiesFilter] = useState("");
    const [assistantOpened, setAssistantOpened] = useState(false);
    const [aiProviders, setAiProviders] = useState<AiProviderInfo[]>([]);
    // Here so the screens can attach what the next question is about
    const [conversations, setConversations] = useState(initialConversations);
    // The health metrics come from Connect, so their tab only shows while logged in to it
    const healthAvailable = connectUser != null;
    const assistantAvailable = aiProviders.some((p) => p.active && p.ready);

    useEffect(() => {
        if (!appReady) return;
        void loadActivitiesList();
        void loadExercisesList();
        void loadBodyCompositionList();
        void loadBodyMeasurementsList();
        void loadHealthList();
        void loadNutritionList();
        void loadWorkoutsList();
        void loadEquipment();
        void loadDevices();
        void loadProfiles();
    }, [appReady]);

    // Transition keeps the current tab on screen while a lazy one resolves, instead of flashing the fallback
    const setTab = (newTab: Tabs) => {
        startTransition(() => {
            setActivitiesFilter("");
            setTabState(newTab);
        });
    };

    const openActivitiesOf = (date: string) => {
        startTransition(() => {
            setActivitiesFilter(date);
            setTabState(Tabs.ACTIVITIES);
        });
    };

    // Even when preloaded, lazy suspends once on first render; a transition avoids hiding the tab and React's fallback throttle
    const showEquipment = () => {
        startTransition(() => setEquipmentOpened(true));
    };

    const closeEquipment = () => {
        setEquipmentOpened(false);
    };

    // Like the equipment: a transition avoids the fallback while the lazy dialog resolves
    const showDevices = () => {
        startTransition(() => setDevicesOpened(true));
    };

    const closeDevices = () => {
        setDevicesOpened(false);
    };

    // Like the equipment: a transition avoids the fallback while the lazy dialog resolves
    const showProfiles = () => {
        startTransition(() => setProfilesOpened(true));
    };

    const closeProfiles = () => {
        setProfilesOpened(false);
    };

    // A new profile starts by asking for its data
    const openProfilesOnFirstRun = useEffectEvent(() => {
        void BackendClient.takeFirstRun().then((firstRun) => {
            if (firstRun) showProfiles();
        });
    });

    useEffect(() => {
        if (appReady) openProfilesOnFirstRun();
    }, [appReady]);

    // Whether each provider is ready is checked again each time the assistant opens, so one
    // installed meanwhile can be used
    const refreshAssistant = useEffectEvent(() => {
        void BackendClient.getAiProviders().then(setAiProviders);
    });

    useEffect(() => {
        if (appReady) refreshAssistant();
    }, [appReady, assistantOpened]);

    const leftNavBarItems: NavBarItem[] = [
        {
            label: <span>{translate("home")}</span>,
            onSelected: () => {
                setTab(Tabs.HOME);
            },
            selected: tab == Tabs.HOME,
        },
        {
            label: <span>{translate("activities")}</span>,
            onSelected: () => {
                setTab(Tabs.ACTIVITIES);
            },
            selected: tab == Tabs.ACTIVITIES,
        },
        {
            label: (
                <span>
                    {unloadableWorkouts.size > 0 && (
                        <PriorityHighIcon className="warn-icon" />
                    )}
                    {translate("workouts")}
                </span>
            ),
            onSelected: () => {
                setTab(Tabs.WORKOUTS);
            },
            selected: tab == Tabs.WORKOUTS,
        },
        {
            label: (
                <span>
                    {progressionsAvailable && (
                        <PriorityHighIcon className="warn-icon" />
                    )}
                    {translate("exercises")}
                </span>
            ),
            onSelected: () => {
                setTab(Tabs.EXERCISES);
            },
            selected: tab == Tabs.EXERCISES,
        },
        {
            label: <span>{translate("composition")}</span>,
            onSelected: () => {
                setTab(Tabs.BODY_COMPOSITION);
            },
            selected: tab == Tabs.BODY_COMPOSITION,
        },
        {
            label: <span>{translate("body_measurements")}</span>,
            onSelected: () => {
                setTab(Tabs.BODY_MEASUREMENTS);
            },
            selected: tab == Tabs.BODY_MEASUREMENTS,
        },
        ...(healthAvailable
            ? [
                  {
                      label: <span>{translate("health")}</span>,
                      onSelected: () => {
                          setTab(Tabs.HEALTH);
                      },
                      selected: tab == Tabs.HEALTH,
                  },
              ]
            : []),
        {
            label: <span>{translate("nutrition")}</span>,
            onSelected: () => {
                setTab(Tabs.NUTRITION);
            },
            selected: tab == Tabs.NUTRITION,
        },
    ];

    const rightNavBarItems: NavBarItem[] = [
        {
            label: (
                <span title={translate("assistant")}>
                    <AutoAwesomeIcon />
                </span>
            ),
            onSelected: () => {
                setAssistantOpened(true);
            },
            selected: assistantOpened,
        },
        {
            label: (
                <span>
                    <FitnessCenterIcon />
                </span>
            ),
            onSelected: () => {
                showEquipment();
            },
            selected: false,
        },
        {
            label: (
                <span>
                    <WatchIcon />
                </span>
            ),
            onSelected: () => {
                showDevices();
            },
            selected: false,
        },
        {
            label: (
                <span>
                    <PersonIcon />
                </span>
            ),
            onSelected: () => {
                showProfiles();
            },
            selected: false,
        },
        {
            label: (
                <span title={translate("help")}>
                    <HelpOutlinedIcon />
                </span>
            ),
            onSelected: () => {
                void BackendClient.openHelp(HELP_PAGES[tab]);
            },
            selected: false,
        },
    ];

    return (
        <>
            <div id="viewport">
                <Loading />
                <PromptDialog />

                {appReady && (
                    <AssistantContext
                        value={{
                            available: assistantAvailable,
                            askAbout: (subject) => {
                                setConversations((current) =>
                                    openConversationAbout(current, subject),
                                );
                                setAssistantOpened(true);
                            },
                        }}
                    >
                        <NavBar
                            leftItems={leftNavBarItems}
                            rightItems={rightNavBarItems}
                        />

                        <Assistant
                            open={assistantOpened}
                            onClose={() => setAssistantOpened(false)}
                            conversations={conversations}
                            onConversationsChange={setConversations}
                            providers={aiProviders}
                            onProvidersChange={setAiProviders}
                        />

                        <div className="list-layer">
                            <Suspense fallback={null}>
                                {tab == Tabs.HOME && (
                                    <Home onOpenDay={openActivitiesOf} />
                                )}
                                {tab == Tabs.ACTIVITIES && (
                                    <ActivitiesList
                                        initialFilter={activitiesFilter}
                                    />
                                )}
                                {tab == Tabs.EXERCISES && <ExercisesList />}
                                {tab == Tabs.WORKOUTS && <WorkoutsList />}
                                {tab == Tabs.BODY_COMPOSITION && (
                                    <BodyCompositionList />
                                )}
                                {tab == Tabs.BODY_MEASUREMENTS && (
                                    <BodyMeasurementsList />
                                )}
                                {tab == Tabs.HEALTH && healthAvailable && (
                                    <HealthList />
                                )}
                                {tab == Tabs.NUTRITION && <NutritionList />}
                                {equipmentOpened && (
                                    <Equipment onClose={closeEquipment} />
                                )}
                                {devicesOpened && (
                                    <Devices onClose={closeDevices} />
                                )}
                                {profilesOpened && (
                                    <Profiles onClose={closeProfiles} />
                                )}
                            </Suspense>
                        </div>
                    </AssistantContext>
                )}
            </div>
        </>
    );
}

export default App;
