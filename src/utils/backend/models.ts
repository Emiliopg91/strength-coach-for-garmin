//Auto generated file, do not edit manually

// From src-tauri/src/dto/activities.rs
export interface ActivityDetails {
  activeCalories: number;
  activeTime: number;
  aerobicEffect: number | null;
  anaerobicEffect: number | null;
  bodyBatteryEnd: number | null;
  bodyBatteryStart: number | null;
  connectId: string | null;
  coordinates: ([number, number] | null)[];
  device: string | null;
  distance: number | null;
  feeling: number | null;
  heartRates: (number | null)[];
  hideReport: boolean;
  hideStats: boolean;
  hrZones: HrZones | null;
  laps: ActivityLapDto[];
  name: string;
  notes: string;
  primaryMuscles: string[];
  recordTimes: number[];
  rpe: number | null;
  secondaryMuscles: string[];
  speeds: (number | null)[];
  sport: number;
  steps: ActivityStepDto[];
  subSport: number;
  timerTime: number;
  timestamp: number;
  trainingLoad: number;
}

// From src-tauri/src/dto/activities.rs
export interface ActivityDraft {
  name: string;
  sets: NewActivitySet[];
  workout: number | null;
}

// From src-tauri/src/dto/activities.rs
export interface ActivityLapDto {
  idx: number;
  startLatitude: number | null;
  startLongitude: number | null;
}

// From src-tauri/src/dto/activities.rs
export interface ActivityListItem {
  activeCalories: number;
  bodyBattery: [number, number] | null;
  hadRecord: boolean;
  hasRecord: boolean;
  hasSets: boolean;
  hideStats: boolean;
  intensitySets: number;
  intensitySum: number;
  name: string;
  performanceExercises: number;
  performanceSum: number;
  sport: number;
  subSport: number;
  timerTime: number;
  timestamp: number;
  trainingLoad: number;
}

// From src-tauri/src/dto/activities.rs
export interface ActivityLocation {
  activity: number;
  location: string;
}

// From src-tauri/src/dto/activities.rs
export interface ActivityStepDto {
  duration: number | null;
  durationRef: number | null;
  exCat: number | null;
  exId: number | null;
  idx: number;
  intensity: number | null;
  kind: StepType;
  performance: number | null;
  pr: boolean;
  reps: number | null;
  repsRef: number | null;
  startOffset: number | null;
  wasPr: boolean;
  weight: number | null;
  weightRef: number | null;
}

// From src-tauri/src/dto/activities.rs
export interface ActivityUpdate {
  sets: ActivityStepDto[];
  timestamp: number;
}

// From src-tauri/src/dto/assistant.rs
export interface AiProviderInfo {
  active: boolean;
  effort: Effort;
  id: ProviderId;
  model: string;
  models: string[];
  name: string;
  ready: boolean;
}

// From src-tauri/src/dto/app.rs
export enum AppEnvironment {
	Debug = "Debug",
	Release = "Release",
	AppImage = "AppImage",
}

// From src-tauri/src/dto/assistant.rs
export interface AssistantExchange {
  answer: string;
  end: AssistantReplyEnd;
  question: string;
  subject: string | null;
}

// From src-tauri/src/dto/assistant.rs
export interface AssistantMemoryItem {
  created: number;
  id: number;
  text: string;
}

// From src-tauri/src/dto/assistant.rs
export interface AssistantReply {
  end: AssistantReplyEnd;
  text: string;
}

// From src-tauri/src/dto/assistant.rs
export enum AssistantReplyEnd {
	Complete = "Complete",
	Refused = "Refused",
	Truncated = "Truncated",
	Cancelled = "Cancelled",
}

// From src-tauri/src/dto/assistant.rs
export type AssistantStreamEvent =
  | { kind: "delta"; text: string }
  | { kind: "activity"; text: string }
  | { kind: "thinking" };

// From src-tauri/src/dto/body.rs
export interface BodyCompositionItem {
  date: number;
  fatRatio: number;
  muscleMass: number;
  waterRatio: number;
  weight: number;
}

// From src-tauri/src/dto/body.rs
export interface BodyMeasurementsItem {
  arm: number | null;
  chest: number | null;
  date: number;
  hips: number | null;
  neck: number | null;
  thigh: number | null;
  waist: number | null;
}

// From src-tauri/src/dto/exercises.rs
export interface CatalogExercise {
  id: number;
  primaryMuscles: string[];
  repTime: number | null;
  secondaryMuscles: string[];
  zones: number[];
}

// From src-tauri/src/dto/foods.rs
export interface CustomFood {
  food: Food;
  other: OtherNutrients;
}

// From src-tauri/src/dto/foods.rs
export interface CustomFoodValues {
  brand: string | null;
  id: string | null;
  name: string;
  nutrients: FoodNutrients;
  other: OtherNutrients;
  unit: string;
  units: number;
}

// From src-tauri/src/dto/foods.rs
export interface CustomMeal {
  foods: RecipeIngredient[];
  id: number | null;
  name: string;
}

// From src-tauri/src/dto/foods.rs
export interface CustomMealSummary {
  foods: RecipeIngredient[] | null;
  id: number;
  name: string;
}

// From src-tauri/src/dto/devices.rs
export interface DeviceListItem {
  connectRegistered: boolean;
  lastActivitySync: number | null;
  model: string;
  name: string;
  serialNumber: string;
  strengthWorkout: boolean;
  usbRegistered: boolean;
}

// From src-tauri/src/dao/user/mod.rs
export enum DistanceUnit {
	Kilometers = "Kilometers",
	Miles = "Miles",
}

// From src-tauri/src/ai/types.rs
export enum Effort {
	Low = "Low",
	Medium = "Medium",
	High = "High",
}

// From src-tauri/src/dto/equipment.rs
export interface EquipmentItem {
  count: number;
  exercises: number;
  id: number;
  kind: EquipmentKind;
  name: string;
  weight: number;
  weights: number[];
  zone: number;
}

// From src-tauri/src/dao/equipment/mod.rs
export enum EquipmentKind {
	Barbell = "Barbell",
	Dumbbell = "Dumbbell",
	AdjustableDumbbell = "AdjustableDumbbell",
	Plate = "Plate",
	Ballast = "Ballast",
	Band = "Band",
}

// From src-tauri/src/dto/equipment.rs
export interface EquipmentUpdate {
  count: number;
  id: number | null;
  kind: EquipmentKind;
  name: string;
  weight: number;
  weights: number[];
  zone: number;
}

// From src-tauri/src/dto/equipment.rs
export interface EquipmentZoneItem {
  id: number;
  name: string;
}

// From src-tauri/src/dao/exercises/mod.rs
export interface Exercise {
  category: number;
  dismissedProgression: number | null;
  exerciseCategory: ExerciseCategory | null;
  id: number;
  muscles: MuscleExercise[];
  name: string;
  notes: string | null;
  progression: boolean;
  reps: string;
  unilateral: boolean;
  weight: number;
}

// From src-tauri/src/dto/exercises.rs
export interface ExerciseActivity {
  series: ActivityStepDto[];
  weight: number | null;
}

// From src-tauri/src/dao/exercises/category.rs
export interface ExerciseCategory {
  id: number;
  name: string;
}

// From src-tauri/src/dto/exercises.rs
export interface ExerciseDetails {
  activities: Record<string, ExerciseActivity>;
  category: number;
  id: number;
  loadings: ZoneLoading[];
  notes: string | null;
  prDate: number;
  primaryMuscles: string[];
  progWeight: number;
  progression: boolean;
  reps: number;
  repsRange: string;
  secondaryMuscles: string[];
  unilateral: boolean;
  weight: number;
  workouts: string[];
}

// From src-tauri/src/dto/exercises.rs
export interface ExerciseListItem {
  active: boolean;
  category: number;
  date: number;
  id: number;
  notes: string | null;
  progression: boolean;
  reps: number;
  stall: boolean;
  unilateral: boolean;
  used: boolean;
  weight: number;
}

// From src-tauri/src/dto/equipment.rs
export interface ExerciseLoading {
  ballast: number | null;
  bands: boolean;
  bar: number | null;
  dumbbells: number | null;
  plates: boolean;
}

// From src-tauri/src/dto/foods.rs
export interface Favorites {
  foods: Food[];
  meals: CustomMealSummary[];
}

// From src-tauri/src/dto/foods.rs
export interface Food {
  brand: string | null;
  id: string;
  language: string | null;
  last: FoodPortion | null;
  name: string;
  region: string | null;
  servings: FoodServing[];
  source: string;
}

// From src-tauri/src/dto/foods.rs
export interface FoodDay {
  goals: FoodNutrients;
  meals: FoodMeal[];
}

// From src-tauri/src/dto/foods.rs
export interface FoodLibrary {
  custom: Food[] | null;
  meals: CustomMealSummary[] | null;
  recipes: Food[] | null;
}

// From src-tauri/src/dto/foods.rs
export interface FoodMeal {
  foods: LoggedFood[];
  goals: FoodNutrients;
  id: number;
  name: string;
  nutrients: FoodNutrients;
}

// From src-tauri/src/dto/foods.rs
export interface FoodNutrients {
  calories: number | null;
  carbs: number | null;
  fat: number | null;
  protein: number | null;
}

// From src-tauri/src/dto/foods.rs
export interface FoodPage {
  count: number;
  foods: Food[];
  more: boolean;
}

// From src-tauri/src/dto/foods.rs
export interface FoodPortion {
  quantity: number;
  serving: string;
}

// From src-tauri/src/dto/foods.rs
export interface FoodServing {
  id: string;
  nutrients: FoodNutrients;
  unit: string;
  units: number;
}

// From src-tauri/src/dao/user/mod.rs
export enum Gender {
	Male = "Male",
	Female = "Female",
}

// From src-tauri/src/dto/body.rs
export interface HealthItem {
  awakeSeconds: number | null;
  bodyBatteryCharged: number | null;
  bodyBatteryDrained: number | null;
  bodyBatteryLatest: number | null;
  date: number;
  deepSleepSeconds: number | null;
  hrv: number | null;
  hrvBaselineHigh: number | null;
  hrvBaselineLow: number | null;
  lightSleepSeconds: number | null;
  moderateMinutes: number | null;
  pending: boolean;
  remSleepSeconds: number | null;
  restingHr: number | null;
  sleepEnd: number | null;
  sleepScore: number | null;
  sleepStart: number | null;
  sleepStress: number | null;
  steps: number | null;
  stepsGoal: number | null;
  stress: number | null;
  vigorousMinutes: number | null;
}

// From src-tauri/src/dto/app.rs
export enum HelpPage {
	Home = "Home",
	Activities = "Activities",
	Workouts = "Workouts",
	Exercises = "Exercises",
	BodyComposition = "BodyComposition",
	BodyMeasurements = "BodyMeasurements",
	Health = "Health",
	Nutrition = "Nutrition",
}

// From src-tauri/src/dao/activities/data.rs
export interface HrZones {
  boundaries: number[];
  times: number[];
}

// From src-tauri/src/utils/translations.rs
export enum Languages {
	Spanish = "Spanish",
	English = "English",
}

// From src-tauri/src/dto/equipment.rs
export interface LoadedExercise {
  exCat: number;
  exId: number;
}

// From src-tauri/src/dto/equipment.rs
export interface LoadingIssue {
  dumbbells: number | null;
  exercises: LoadedExercise[];
  kind: LoadingIssueKind;
  nearest: number[];
  steps: number[];
  weight: number | null;
}

// From src-tauri/src/dto/equipment.rs
export enum LoadingIssueKind {
	Weight = "Weight",
	Bars = "Bars",
	Plates = "Plates",
}

// From src-tauri/src/dto/foods.rs
export interface LoggedFood {
  brand: string | null;
  food: Food | null;
  logId: string;
  name: string;
  nutrients: FoodNutrients;
  quantity: number;
  serving: FoodServing | null;
}

// From src-tauri/src/dao/muscles/mod.rs
export interface Muscle {
  name: string;
}

// From src-tauri/src/dao/muscles/exercise.rs
export interface MuscleExercise {
  exCat: number;
  exId: number;
  isPrimary: boolean;
  muscle: string;
  muscleObj: Muscle | null;
}

// From src-tauri/src/dto/activities.rs
export interface MuscleSets {
  exercises: MuscleWorkedBy[];
  primary: number;
  secondary: number;
  weeks: number;
}

// From src-tauri/src/dto/activities.rs
export interface MuscleWorkedBy {
  exCat: number;
  exId: number;
  isPrimary: boolean;
}

// From src-tauri/src/dto/activities.rs
export interface NewActivity {
  duration: number;
  feeling: number | null;
  name: string;
  notes: string | null;
  rpe: number | null;
  sets: NewActivitySet[];
  timestamp: number;
  workout: number | null;
}

// From src-tauri/src/dto/activities.rs
export interface NewActivitySet {
  duration: number | null;
  durationRef: number | null;
  exCat: number | null;
  exId: number | null;
  kind: StepType;
  reps: number;
  repsRef: number | null;
  weight: number;
  weightRef: number | null;
}

// From src-tauri/src/dto/body.rs
export interface NutritionItem {
  caloriesActive: number | null;
  caloriesConsumed: number | null;
  caloriesTotal: number | null;
  carbs: number | null;
  date: number;
  fat: number | null;
  macrosEntered: boolean;
  pending: boolean;
  protein: number | null;
}

// From src-tauri/src/dto/foods.rs
export interface OtherNutrients {
  addedSugars: number | null;
  calcium: number | null;
  cholesterol: number | null;
  fiber: number | null;
  iron: number | null;
  monounsaturatedFat: number | null;
  polyunsaturatedFat: number | null;
  potassium: number | null;
  saturatedFat: number | null;
  sodium: number | null;
  sugar: number | null;
  transFat: number | null;
  vitaminA: number | null;
  vitaminC: number | null;
  vitaminD: number | null;
}

// From src-tauri/src/dto/workouts.rs
export interface PercentLoadBase {
  exCat: number;
  exId: number;
  increment: number;
  oneRm: number;
}

// From src-tauri/src/dto/workouts.rs
export interface PlanResult {
  load: number;
  time: number;
}

// From src-tauri/src/dto/exercises.rs
export interface ProgressionSuggestion {
  reps: number;
  stall: boolean;
  weight: number;
}

// From src-tauri/src/dto/prompts.rs
export enum PromptKind {
	ConnectCredentials = "ConnectCredentials",
	ConnectMfa = "ConnectMfa",
	SudoPassword = "SudoPassword",
	Confirm = "Confirm",
	ConfirmWeb = "ConfirmWeb",
}

// From src-tauri/src/dto/prompts.rs
export interface PromptRequest {
  conversation: number | null;
  detail: string | null;
  id: number;
  kind: PromptKind;
  moreChanges: boolean;
  prefill: string | null;
}

// From src-tauri/src/ai/types.rs
export enum ProviderId {
	ClaudeCode = "ClaudeCode",
	Codex = "Codex",
	Copilot = "Copilot",
}

// From src-tauri/src/dto/foods.rs
export interface Recipe {
  id: string | null;
  ingredients: RecipeIngredient[];
  name: string;
  notes: string | null;
  servings: number;
}

// From src-tauri/src/dto/foods.rs
export interface RecipeIngredient {
  food: Food;
  quantity: number;
  serving: string;
}

// From src-tauri/src/dto/foods.rs
export interface RecipeSummary {
  food: Food | null;
  id: string;
  name: string;
}

// From src-tauri/src/dto/report.rs
export interface ReportData {
  activities: ActivityDetails[];
  bodyComposition: BodyCompositionItem[];
  bodyMeasurements: BodyMeasurementsItem[];
  exercises: ExerciseDetails[];
  user: ReportUser;
}

// From src-tauri/src/dto/report.rs
export interface ReportUser {
  birthDate: string | null;
  gender: Gender | null;
  height: number | null;
  name: string;
}

// From src-tauri/src/dto/app.rs
export interface Settings {
  autoSync: boolean;
  distanceUnit: DistanceUnit;
  language: Languages;
  syncOnStart: boolean;
  weightUnit: WeightUnit;
}

// From src-tauri/src/dao/workouts/step.rs
export enum StepType {
	Exercise = "Exercise",
	Warmup = "Warmup",
	Recovery = "Recovery",
	Cooldown = "Cooldown",
	Rest = "Rest",
	Other = "Other",
	Repeat = "Repeat",
}

// From src-tauri/src/dto/user.rs
export interface UserData {
  birthDate: string | null;
  gender: Gender | null;
  height: number | null;
}

// From src-tauri/src/dao/user/mod.rs
export enum UserKey {
	AutoSync = "AutoSync",
	BirthDate = "BirthDate",
	DistanceUnit = "DistanceUnit",
	Gender = "Gender",
	Height = "Height",
	Language = "Language",
	SyncOnStart = "SyncOnStart",
	WeightUnit = "WeightUnit",
}

// From src-tauri/src/dao/user/mod.rs
export enum WeightUnit {
	Kilograms = "Kilograms",
	Pounds = "Pounds",
}

// From src-tauri/src/dao/workouts/mod.rs
export interface Workout {
  connectCreatedTime: number | null;
  connectId: string | null;
  enabled: boolean;
  id: number;
  name: string;
  notes: string | null;
  progression: boolean;
  steps: WorkoutStep[];
  zone: number | null;
}

// From src-tauri/src/dto/workouts.rs
export interface WorkoutActivity {
  date: number;
  hideStats: boolean;
  reps: number;
  repsRef: number;
  time: number;
  timeRef: number;
  volume: number;
  volumeRef: number;
}

// From src-tauri/src/dto/workouts.rs
export interface WorkoutDetails {
  activities: WorkoutActivity[];
  activityCount: number;
  avgTime: number;
  avgVolume: number;
  enabled: boolean;
  id: number;
  latestActivity: number | null;
  loadingIssues: LoadingIssue[];
  name: string;
  notes: string | null;
  primaryMuscles: string[];
  progression: boolean;
  secondaryMuscles: string[];
  steps: WorkoutStep[];
  zone: number | null;
}

// From src-tauri/src/dto/workouts.rs
export interface WorkoutListItem {
  activities: number;
  avgLoad: number;
  avgTime: number;
  enabled: boolean;
  hasSteps: boolean;
  id: number;
  latestActivity: number | null;
  loadActivities: number;
  name: string;
}

// From src-tauri/src/dto/equipment.rs
export interface WorkoutLoadingIssues {
  issues: LoadingIssue[];
  workout: string;
}

// From src-tauri/src/dto/workouts.rs
export interface WorkoutPlanListItem {
  activity: number | null;
  date: number;
  result: PlanResult | null;
  workout: number;
}

// From src-tauri/src/dao/workouts/step.rs
export interface WorkoutStep {
  beginIdx: number | null;
  exCat: number | null;
  exId: number | null;
  exercise: Exercise | null;
  idx: number;
  kind: StepType;
  notes: string | null;
  oneRmPct: number | null;
  reps: number | null;
  time: number | null;
  weight: number | null;
}

// From src-tauri/src/dto/equipment.rs
export interface ZoneLoading {
  loading: ExerciseLoading;
  zone: number;
}

