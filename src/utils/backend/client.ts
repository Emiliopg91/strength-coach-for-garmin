//Auto generated file, do not edit manually

import { Channel, invoke, InvokeArgs } from "@tauri-apps/api/core";

import { ActivityDetails, ActivityDraft, ActivityListItem, ActivityUpdate, AiProviderInfo, AppEnvironment, AssistantExchange, AssistantMemoryItem, AssistantReply, AssistantStreamEvent, BodyCompositionItem, BodyMeasurementsItem, CatalogExercise, CustomFood, CustomFoodValues, CustomMeal, CustomMealSummary, DeviceListItem, Effort, EquipmentItem, EquipmentUpdate, EquipmentZoneItem, ExerciseDetails, ExerciseListItem, ExerciseLoading, Favorites, Food, FoodDay, FoodLibrary, FoodNutrients, FoodPage, FoodPortion, HealthItem, HelpPage, LoadingIssue, MuscleSets, NewActivity, NutritionItem, PercentLoadBase, ProgressionSuggestion, ProviderId, Recipe, RecipeIngredient, RecipeSummary, ReportData, Settings, UserData, UserKey, Workout, WorkoutDetails, WorkoutListItem, WorkoutLoadingIssues, WorkoutPlanListItem, WorkoutStep } from "./models";

export class BackendClient {

    private static DONT_LOG_COMMANDS: string[] = ["answer_prompt"];

	// From src-tauri/src/logic/body/commands.rs
	public static addBodyComposition(composition: BodyCompositionItem): Promise<void> {
	  return BackendClient.inner_invoke("add_body_composition", { composition }); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static addPlannedWorkout(dates: number[], workout: number): Promise<void> {
	  return BackendClient.inner_invoke("add_planned_workout", { dates, workout }); 
	}
	

	// From src-tauri/src/logic/prompts/commands.rs
	public static answerPrompt(id: number, values: string[] | null): Promise<void> {
	  return BackendClient.inner_invoke("answer_prompt", { id, values }); 
	}
	

	// From src-tauri/src/logic/exercises/commands.rs
	public static applyProgressionSuggestion(category: number, id: number, suggestion: ProgressionSuggestion): Promise<void> {
	  return BackendClient.inner_invoke("apply_progression_suggestion", { category, id, suggestion }); 
	}
	

	// From src-tauri/src/logic/assistant/commands.rs
	public static askAssistant(conversation: number, question: string, onEvent: (message: AssistantStreamEvent) => void): Promise<AssistantReply> {
	  return BackendClient.inner_invoke("ask_assistant", { conversation, question, onEvent: BackendClient.channel("ask_assistant", onEvent) }); 
	}
	

	// From src-tauri/src/logic/assistant/commands.rs
	public static assistantExportReady(): Promise<void> {
	  return BackendClient.inner_invoke("assistant_export_ready"); 
	}
	

	// From src-tauri/src/logic/exercises/commands.rs
	public static availableAnyProgressionSuggestions(): Promise<boolean> {
	  return BackendClient.inner_invoke("available_any_progression_suggestions"); 
	}
	

	// From src-tauri/src/logic/app/commands.rs
	public static backupProfile(): Promise<void> {
	  return BackendClient.inner_invoke("backup_profile"); 
	}
	

	// From src-tauri/src/logic/assistant/commands.rs
	public static cancelAssistant(conversation: number): Promise<void> {
	  return BackendClient.inner_invoke("cancel_assistant", { conversation }); 
	}
	

	// From src-tauri/src/logic/assistant/commands.rs
	public static closeAssistantConversation(conversation: number): Promise<void> {
	  return BackendClient.inner_invoke("close_assistant_conversation", { conversation }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static connectLoggedUser(): Promise<string | null> {
	  return BackendClient.inner_invoke("connect_logged_user"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static connectLogin(): Promise<string | null> {
	  return BackendClient.inner_invoke("connect_login"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static connectLogout(): Promise<void> {
	  return BackendClient.inner_invoke("connect_logout"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static copyLoggedFoods(from: number, logIds: string[], to: number, meal: number): Promise<FoodDay | null> {
	  return BackendClient.inner_invoke("copy_logged_foods", { from, logIds, to, meal }); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static createActivity(activity: NewActivity): Promise<void> {
	  return BackendClient.inner_invoke("create_activity", { activity }); 
	}
	

	// From src-tauri/src/logic/app/commands.rs
	public static createProfile(name: string): Promise<void> {
	  return BackendClient.inner_invoke("create_profile", { name }); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static deleteActivity(timestamp: number): Promise<void> {
	  return BackendClient.inner_invoke("delete_activity", { timestamp }); 
	}
	

	// From src-tauri/src/logic/assistant/commands.rs
	public static deleteAssistantMemory(id: number): Promise<void> {
	  return BackendClient.inner_invoke("delete_assistant_memory", { id }); 
	}
	

	// From src-tauri/src/logic/body/commands.rs
	public static deleteBodyComposition(date: number): Promise<void> {
	  return BackendClient.inner_invoke("delete_body_composition", { date }); 
	}
	

	// From src-tauri/src/logic/body/commands.rs
	public static deleteBodyMeasurements(date: number): Promise<void> {
	  return BackendClient.inner_invoke("delete_body_measurements", { date }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static deleteCustomFood(id: string): Promise<void> {
	  return BackendClient.inner_invoke("delete_custom_food", { id }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static deleteCustomMeal(id: number): Promise<void> {
	  return BackendClient.inner_invoke("delete_custom_meal", { id }); 
	}
	

	// From src-tauri/src/logic/equipment/commands.rs
	public static deleteEquipment(id: number): Promise<void> {
	  return BackendClient.inner_invoke("delete_equipment", { id }); 
	}
	

	// From src-tauri/src/logic/equipment/commands.rs
	public static deleteEquipmentZone(id: number): Promise<void> {
	  return BackendClient.inner_invoke("delete_equipment_zone", { id }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static deleteLoggedFood(date: number, logId: string): Promise<void> {
	  return BackendClient.inner_invoke("delete_logged_food", { date, logId }); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static deletePlannedWorkout(date: number, workout: number): Promise<void> {
	  return BackendClient.inner_invoke("delete_planned_workout", { date, workout }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static deleteRecipe(id: string): Promise<void> {
	  return BackendClient.inner_invoke("delete_recipe", { id }); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static deleteWorkout(workout: number): Promise<void> {
	  return BackendClient.inner_invoke("delete_workout", { workout }); 
	}
	

	// From src-tauri/src/logic/exercises/commands.rs
	public static dismissProgressionSuggestion(category: number, id: number): Promise<void> {
	  return BackendClient.inner_invoke("dismiss_progression_suggestion", { category, id }); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static downloadActivity(timestamp: number): Promise<void> {
	  return BackendClient.inner_invoke("download_activity", { timestamp }); 
	}
	

	// From src-tauri/src/logic/assistant/commands.rs
	public static exportAssistantConversation(exchanges: AssistantExchange[]): Promise<void> {
	  return BackendClient.inner_invoke("export_assistant_conversation", { exchanges }); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static exportPlanning(): Promise<void> {
	  return BackendClient.inner_invoke("export_planning"); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static exportWorkout(workout: number): Promise<void> {
	  return BackendClient.inner_invoke("export_workout", { workout }); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static getActivities(limit: number | null): Promise<ActivityListItem[]> {
	  return BackendClient.inner_invoke("get_activities", { limit }); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static getActivitiesToCompare(timestamps: number[]): Promise<ActivityDetails[]> {
	  return BackendClient.inner_invoke("get_activities_to_compare", { timestamps }); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static getActivityDetails(timestamp: number): Promise<ActivityDetails> {
	  return BackendClient.inner_invoke("get_activity_details", { timestamp }); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static getActivityDraft(timestamp: number): Promise<ActivityDraft> {
	  return BackendClient.inner_invoke("get_activity_draft", { timestamp }); 
	}
	

	// From src-tauri/src/logic/assistant/commands.rs
	public static getAiProviders(): Promise<AiProviderInfo[]> {
	  return BackendClient.inner_invoke("get_ai_providers"); 
	}
	

	// From src-tauri/src/logic/assistant/commands.rs
	public static getAssistantExport(): Promise<AssistantExchange[]> {
	  return BackendClient.inner_invoke("get_assistant_export"); 
	}
	

	// From src-tauri/src/logic/assistant/commands.rs
	public static getAssistantMemories(): Promise<AssistantMemoryItem[]> {
	  return BackendClient.inner_invoke("get_assistant_memories"); 
	}
	

	// From src-tauri/src/logic/body/commands.rs
	public static getBodyComposition(): Promise<BodyCompositionItem[]> {
	  return BackendClient.inner_invoke("get_body_composition"); 
	}
	

	// From src-tauri/src/logic/body/commands.rs
	public static getBodyMeasurements(): Promise<BodyMeasurementsItem[]> {
	  return BackendClient.inner_invoke("get_body_measurements"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static getCustomFoodUnits(): Promise<string[]> {
	  return BackendClient.inner_invoke("get_custom_food_units"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static getCustomFoods(): Promise<CustomFood[]> {
	  return BackendClient.inner_invoke("get_custom_foods"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static getCustomMeal(id: number): Promise<CustomMeal> {
	  return BackendClient.inner_invoke("get_custom_meal", { id }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static getCustomMeals(): Promise<CustomMealSummary[]> {
	  return BackendClient.inner_invoke("get_custom_meals"); 
	}
	

	// From src-tauri/src/logic/app/commands.rs
	public static getEnvironment(): Promise<AppEnvironment> {
	  return BackendClient.inner_invoke("get_environment"); 
	}
	

	// From src-tauri/src/logic/equipment/commands.rs
	public static getEquipment(): Promise<EquipmentItem[]> {
	  return BackendClient.inner_invoke("get_equipment"); 
	}
	

	// From src-tauri/src/logic/equipment/commands.rs
	public static getEquipmentZones(): Promise<EquipmentZoneItem[]> {
	  return BackendClient.inner_invoke("get_equipment_zones"); 
	}
	

	// From src-tauri/src/logic/exercises/commands.rs
	public static getExerciseDetails(category: number, id: number): Promise<ExerciseDetails> {
	  return BackendClient.inner_invoke("get_exercise_details", { category, id }); 
	}
	

	// From src-tauri/src/logic/exercises/commands.rs
	public static getExercises(): Promise<ExerciseListItem[]> {
	  return BackendClient.inner_invoke("get_exercises"); 
	}
	

	// From src-tauri/src/logic/exercises/commands.rs
	public static getExercisesCatalog(): Promise<Record<number, CatalogExercise[]>> {
	  return BackendClient.inner_invoke("get_exercises_catalog"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static getFavorites(): Promise<Favorites> {
	  return BackendClient.inner_invoke("get_favorites"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static getFoodDay(date: number): Promise<FoodDay | null> {
	  return BackendClient.inner_invoke("get_food_day", { date }); 
	}
	

	// From src-tauri/src/logic/body/commands.rs
	public static getHealth(): Promise<HealthItem[]> {
	  return BackendClient.inner_invoke("get_health"); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static getHeatmapData(): Promise<[number, number, number, number][][]> {
	  return BackendClient.inner_invoke("get_heatmap_data"); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static getLoadingIssues(zone: number | null, steps: WorkoutStep[]): Promise<LoadingIssue[]> {
	  return BackendClient.inner_invoke("get_loading_issues", { zone, steps }); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static getMuscleSets(since: number): Promise<Record<string, MuscleSets>> {
	  return BackendClient.inner_invoke("get_muscle_sets", { since }); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static getNextPlannedWorkout(): Promise<WorkoutPlanListItem | null> {
	  return BackendClient.inner_invoke("get_next_planned_workout"); 
	}
	

	// From src-tauri/src/logic/body/commands.rs
	public static getNutrition(): Promise<NutritionItem[]> {
	  return BackendClient.inner_invoke("get_nutrition"); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static getPercentLoadBases(): Promise<PercentLoadBase[]> {
	  return BackendClient.inner_invoke("get_percent_load_bases"); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static getPlannedWorkouts(): Promise<WorkoutPlanListItem[]> {
	  return BackendClient.inner_invoke("get_planned_workouts"); 
	}
	

	// From src-tauri/src/logic/app/commands.rs
	public static getProfileName(): Promise<string> {
	  return BackendClient.inner_invoke("get_profile_name"); 
	}
	

	// From src-tauri/src/logic/app/commands.rs
	public static getProfiles(): Promise<string[]> {
	  return BackendClient.inner_invoke("get_profiles"); 
	}
	

	// From src-tauri/src/logic/exercises/commands.rs
	public static getProgressionStatus(category: number, id: number): Promise<ProgressionSuggestion | null> {
	  return BackendClient.inner_invoke("get_progression_status", { category, id }); 
	}
	

	// From src-tauri/src/logic/exercises/commands.rs
	public static getProgressionSuggestion(category: number, id: number): Promise<ProgressionSuggestion | null> {
	  return BackendClient.inner_invoke("get_progression_suggestion", { category, id }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static getRecentFoods(date: number, meals: number[]): Promise<Food[][]> {
	  return BackendClient.inner_invoke("get_recent_foods", { date, meals }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static getRecipe(id: string): Promise<Recipe> {
	  return BackendClient.inner_invoke("get_recipe", { id }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static getRecipes(): Promise<RecipeSummary[]> {
	  return BackendClient.inner_invoke("get_recipes"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static getRegisteredDevices(): Promise<DeviceListItem[]> {
	  return BackendClient.inner_invoke("get_registered_devices"); 
	}
	

	// From src-tauri/src/logic/report/commands.rs
	public static getReportData(from: number, to: number): Promise<ReportData> {
	  return BackendClient.inner_invoke("get_report_data", { from, to }); 
	}
	

	// From src-tauri/src/logic/user/commands.rs
	public static getSettings(): Promise<Settings> {
	  return BackendClient.inner_invoke("get_settings"); 
	}
	

	// From src-tauri/src/logic/exercises/commands.rs
	public static getSuggestionLoadingIssues(category: number, id: number, suggestion: ProgressionSuggestion): Promise<WorkoutLoadingIssues[]> {
	  return BackendClient.inner_invoke("get_suggestion_loading_issues", { category, id, suggestion }); 
	}
	

	// From src-tauri/src/logic/app/commands.rs
	public static getTranslations(): Promise<Record<string, string>> {
	  return BackendClient.inner_invoke("get_translations"); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static getUnloadableWorkouts(): Promise<number[]> {
	  return BackendClient.inner_invoke("get_unloadable_workouts"); 
	}
	

	// From src-tauri/src/logic/user/commands.rs
	public static getUser(): Promise<UserData> {
	  return BackendClient.inner_invoke("get_user"); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static getWarmupLoads(category: number, id: number, zone: number | null, pcts: number[]): Promise<(number | null)[]> {
	  return BackendClient.inner_invoke("get_warmup_loads", { category, id, zone, pcts }); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static getWorkoutDetails(id: number): Promise<WorkoutDetails> {
	  return BackendClient.inner_invoke("get_workout_details", { id }); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static getWorkoutDraft(workout: number): Promise<ActivityDraft> {
	  return BackendClient.inner_invoke("get_workout_draft", { workout }); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static getWorkoutList(): Promise<WorkoutListItem[]> {
	  return BackendClient.inner_invoke("get_workout_list"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static importFromConnect(): Promise<number> {
	  return BackendClient.inner_invoke("import_from_connect"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static importFromDevice(serial: string): Promise<number> {
	  return BackendClient.inner_invoke("import_from_device", { serial }); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static importFromFiles(): Promise<number> {
	  return BackendClient.inner_invoke("import_from_files"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static importHealthFromConnect(): Promise<number> {
	  return BackendClient.inner_invoke("import_health_from_connect"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static importNutritionFromConnect(): Promise<number> {
	  return BackendClient.inner_invoke("import_nutrition_from_connect"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static importWeightFromConnect(): Promise<number> {
	  return BackendClient.inner_invoke("import_weight_from_connect"); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static importWorkouts(): Promise<number> {
	  return BackendClient.inner_invoke("import_workouts"); 
	}
	

	// From src-tauri/src/logic/report/commands.rs
	public static loadReport(from: number, to: number): Promise<void> {
	  return BackendClient.inner_invoke("load_report", { from, to }); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static loadWorkoutPage(workout: number): Promise<void> {
	  return BackendClient.inner_invoke("load_workout_page", { workout }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static logCustomMeal(date: number, meal: number, id: number, foods: RecipeIngredient[]): Promise<FoodDay | null> {
	  return BackendClient.inner_invoke("log_custom_meal", { date, meal, id, foods }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static logFood(date: number, meal: number, food: Food, serving: string, quantity: number): Promise<FoodDay | null> {
	  return BackendClient.inner_invoke("log_food", { date, meal, food, serving, quantity }); 
	}
	

	// From src-tauri/src/logic/app/commands.rs
	public static notifyFrontendReady(): Promise<void> {
	  return BackendClient.inner_invoke("notify_frontend_ready"); 
	}
	

	// From src-tauri/src/logic/app/commands.rs
	public static openHelp(page: HelpPage): Promise<void> {
	  return BackendClient.inner_invoke("open_help", { page }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static preloadFavorites(): Promise<Favorites | null> {
	  return BackendClient.inner_invoke("preload_favorites"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static preloadFoodLibrary(): Promise<FoodLibrary> {
	  return BackendClient.inner_invoke("preload_food_library"); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static quickAddFood(date: number, meal: number, name: string | null, nutrients: FoodNutrients): Promise<FoodDay | null> {
	  return BackendClient.inner_invoke("quick_add_food", { date, meal, name, nutrients }); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static recalculateWorkoutNotes(workout: number): Promise<void> {
	  return BackendClient.inner_invoke("recalculate_workout_notes", { workout }); 
	}
	

	// From src-tauri/src/logic/app/commands.rs
	public static renameProfile(name: string): Promise<void> {
	  return BackendClient.inner_invoke("rename_profile", { name }); 
	}
	

	// From src-tauri/src/logic/report/commands.rs
	public static reportReady(): Promise<void> {
	  return BackendClient.inner_invoke("report_ready"); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static reschedulePlannedWorkout(date: number, workout: number, newDate: number): Promise<void> {
	  return BackendClient.inner_invoke("reschedule_planned_workout", { date, workout, newDate }); 
	}
	

	// From src-tauri/src/logic/app/commands.rs
	public static restoreProfile(): Promise<void> {
	  return BackendClient.inner_invoke("restore_profile"); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static saveActivityNotes(timestamp: number, notes: string | null): Promise<void> {
	  return BackendClient.inner_invoke("save_activity_notes", { timestamp, notes }); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static saveActivitySets(details: ActivityUpdate): Promise<void> {
	  return BackendClient.inner_invoke("save_activity_sets", { details }); 
	}
	

	// From src-tauri/src/logic/body/commands.rs
	public static saveBodyMeasurements(measurements: BodyMeasurementsItem): Promise<void> {
	  return BackendClient.inner_invoke("save_body_measurements", { measurements }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static saveCustomFood(food: CustomFoodValues): Promise<Food | null> {
	  return BackendClient.inner_invoke("save_custom_food", { food }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static saveCustomMeal(meal: CustomMeal): Promise<void> {
	  return BackendClient.inner_invoke("save_custom_meal", { meal }); 
	}
	

	// From src-tauri/src/logic/equipment/commands.rs
	public static saveEquipment(equipment: EquipmentUpdate): Promise<void> {
	  return BackendClient.inner_invoke("save_equipment", { equipment }); 
	}
	

	// From src-tauri/src/logic/equipment/commands.rs
	public static saveEquipmentZone(id: number | null, name: string): Promise<number> {
	  return BackendClient.inner_invoke("save_equipment_zone", { id, name }); 
	}
	

	// From src-tauri/src/logic/exercises/commands.rs
	public static saveExerciseNotes(category: number, id: number, notes: string): Promise<void> {
	  return BackendClient.inner_invoke("save_exercise_notes", { category, id, notes }); 
	}
	

	// From src-tauri/src/logic/body/commands.rs
	public static saveMacros(date: number, protein: number | null, carbs: number | null, fat: number | null): Promise<void> {
	  return BackendClient.inner_invoke("save_macros", { date, protein, carbs, fat }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static saveRecipe(recipe: Recipe): Promise<void> {
	  return BackendClient.inner_invoke("save_recipe", { recipe }); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static saveWorkout(edit: boolean, workout: Workout): Promise<void> {
	  return BackendClient.inner_invoke("save_workout", { edit, workout }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static searchFoods(query: string, start: number): Promise<FoodPage> {
	  return BackendClient.inner_invoke("search_foods", { query, start }); 
	}
	

	// From src-tauri/src/logic/assistant/commands.rs
	public static selectAiProvider(provider: ProviderId | null): Promise<void> {
	  return BackendClient.inner_invoke("select_ai_provider", { provider }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static sendToConnect(workout: number, serial: string): Promise<void> {
	  return BackendClient.inner_invoke("send_to_connect", { workout, serial }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static sendToDevice(workout: number, serial: string): Promise<void> {
	  return BackendClient.inner_invoke("send_to_device", { workout, serial }); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static setActivityFeeling(timestamp: number, feeling: number | null): Promise<void> {
	  return BackendClient.inner_invoke("set_activity_feeling", { timestamp, feeling }); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static setActivityHideReport(timestamp: number, hide: boolean): Promise<void> {
	  return BackendClient.inner_invoke("set_activity_hide_report", { timestamp, hide }); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static setActivityHideStats(timestamp: number, hide: boolean): Promise<void> {
	  return BackendClient.inner_invoke("set_activity_hide_stats", { timestamp, hide }); 
	}
	

	// From src-tauri/src/logic/activities/commands.rs
	public static setActivityRpe(timestamp: number, rpe: number | null): Promise<void> {
	  return BackendClient.inner_invoke("set_activity_rpe", { timestamp, rpe }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static setDeviceName(serial: string, name: string): Promise<string> {
	  return BackendClient.inner_invoke("set_device_name", { serial, name }); 
	}
	

	// From src-tauri/src/logic/equipment/commands.rs
	public static setExerciseLoading(category: number, id: number, zone: number, loading: ExerciseLoading | null): Promise<void> {
	  return BackendClient.inner_invoke("set_exercise_loading", { category, id, zone, loading }); 
	}
	

	// From src-tauri/src/logic/exercises/commands.rs
	public static setExerciseProgression(category: number, id: number, value: boolean): Promise<void> {
	  return BackendClient.inner_invoke("set_exercise_progression", { category, id, value }); 
	}
	

	// From src-tauri/src/logic/exercises/commands.rs
	public static setExerciseProgressionParameters(category: number, id: number, reps: string, weight: number): Promise<void> {
	  return BackendClient.inner_invoke("set_exercise_progression_parameters", { category, id, reps, weight }); 
	}
	

	// From src-tauri/src/logic/exercises/commands.rs
	public static setExerciseUnilateral(category: number, id: number, value: boolean): Promise<void> {
	  return BackendClient.inner_invoke("set_exercise_unilateral", { category, id, value }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static setFavoriteFood(food: Food, portion: FoodPortion, favorite: boolean): Promise<void> {
	  return BackendClient.inner_invoke("set_favorite_food", { food, portion, favorite }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static setFavoriteMeal(id: number, favorite: boolean): Promise<void> {
	  return BackendClient.inner_invoke("set_favorite_meal", { id, favorite }); 
	}
	

	// From src-tauri/src/logic/exercises/commands.rs
	public static setProgressionStatus(category: number, id: number, weight: number, reps: number): Promise<void> {
	  return BackendClient.inner_invoke("set_progression_status", { category, id, weight, reps }); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static setWorkoutProgression(workout: number, value: boolean): Promise<void> {
	  return BackendClient.inner_invoke("set_workout_progression", { workout, value }); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static setWorkoutStatus(workout: number, status: boolean): Promise<void> {
	  return BackendClient.inner_invoke("set_workout_status", { workout, status }); 
	}
	

	// From src-tauri/src/logic/assistant/commands.rs
	public static suggestAssistantTitle(question: string, subject: string | null): Promise<string | null> {
	  return BackendClient.inner_invoke("suggest_assistant_title", { question, subject }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static suggestFoods(query: string): Promise<string[]> {
	  return BackendClient.inner_invoke("suggest_foods", { query }); 
	}
	

	// From src-tauri/src/logic/app/commands.rs
	public static switchProfile(name: string): Promise<void> {
	  return BackendClient.inner_invoke("switch_profile", { name }); 
	}
	

	// From src-tauri/src/logic/app/commands.rs
	public static takeFirstRun(): Promise<boolean> {
	  return BackendClient.inner_invoke("take_first_run"); 
	}
	

	// From src-tauri/src/logic/assistant/commands.rs
	public static updateAiProvider(provider: ProviderId, model: string, effort: Effort): Promise<void> {
	  return BackendClient.inner_invoke("update_ai_provider", { provider, model, effort }); 
	}
	

	// From src-tauri/src/logic/garmin/commands.rs
	public static updateLoggedFood(date: number, logId: string, quantity: number): Promise<FoodDay | null> {
	  return BackendClient.inner_invoke("update_logged_food", { date, logId, quantity }); 
	}
	

	// From src-tauri/src/logic/user/commands.rs
	public static updateUserValue(key: UserKey, value: string): Promise<void> {
	  return BackendClient.inner_invoke("update_user_value", { key, value }); 
	}
	

	// From src-tauri/src/logic/workouts/commands.rs
	public static workoutPrintReady(workout: string): Promise<void> {
	  return BackendClient.inner_invoke("workout_print_ready", { workout }); 
	}
	


	private static channel<T>(method: string, callback: (message: T) => void): Channel<T> {
		const do_log = !BackendClient.DONT_LOG_COMMANDS.includes(method);
		return new Channel<T>((message) => {
			if(do_log) {
				console.debug("Received message of command '"+method+"': ", message);
			}
			callback(message);
		});
	}

	private static inner_invoke<R>(method: string, payload?: InvokeArgs): Promise<R> {
		const do_log = !BackendClient.DONT_LOG_COMMANDS.includes(method);
		if(do_log) {
			console.debug("Invoking command '"+method+"', payload: ", payload);
		}
		return invoke<R>(method, payload).then(
			(response) => {
				if(do_log) {
					console.debug("Finished command '"+method+"', response: ", response);
				}
				return response;
			},
			(err: unknown) => {
				if(do_log) {
					console.debug("Failed command '"+method+"', reason: ", err);
				}
				throw err;
			},
		);
	}
}