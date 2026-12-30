use chrono::{NaiveDate, NaiveDateTime, TimeZone, Utc};
use serde::{Deserialize, Deserializer, Serialize, de::Error};

/// Device entry returned from the device registration endpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSummary {
    pub display_name: String,
    pub unit_id: u64,
    pub workout_capable: bool,
    pub strength_workout_capable: bool,
}

/// Activity summary returned from the activity list endpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivitySummary {
    pub activity_id: u64,
    #[serde(default)]
    pub activity_name: Option<String>,
    /// Start time in local timezone (ISO 8601 format)
    #[serde(default)]
    pub start_time_local: Option<String>,
    /// Start time in GMT (ISO 8601 format)
    #[serde(default)]
    pub start_time_gmt: Option<String>,
    #[serde(default)]
    pub activity_type: Option<ActivityType>,
    /// Distance in meters
    #[serde(default)]
    pub distance: Option<f64>,
    /// Duration in seconds
    #[serde(default)]
    pub duration: Option<f64>,
    /// Elapsed duration in seconds (including pauses)
    #[serde(default)]
    pub elapsed_duration: Option<f64>,
    /// Moving duration in seconds
    #[serde(default)]
    pub moving_duration: Option<f64>,
    #[serde(default)]
    pub calories: Option<f64>,
    /// Average heart rate in bpm
    #[serde(default)]
    pub average_hr: Option<f64>,
    /// Maximum heart rate in bpm
    #[serde(default)]
    pub max_hr: Option<f64>,
    /// Average speed in m/s
    #[serde(default)]
    pub average_speed: Option<f64>,
    /// Maximum speed in m/s
    #[serde(default)]
    pub max_speed: Option<f64>,
    /// Total elevation gain in meters
    #[serde(default)]
    pub elevation_gain: Option<f64>,
    /// Total elevation loss in meters
    #[serde(default)]
    pub elevation_loss: Option<f64>,
    #[serde(default)]
    pub average_running_cadence_in_steps_per_minute: Option<f64>,
    #[serde(default)]
    pub steps: Option<u64>,
    #[serde(default)]
    pub has_polyline: Option<bool>,
    #[serde(default)]
    pub owner_display_name: Option<String>,
    /// Start time in milliseconds since the epoch
    #[serde(default)]
    pub begin_timestamp: Option<u64>,
    /// Place name Connect gives the activity from its GPS start
    #[serde(default)]
    pub location_name: Option<String>,
}

impl ActivitySummary {
    /// Start time in seconds since the epoch, which is how the app identifies the activities.
    pub fn start(&self) -> Option<u32> {
        u32::try_from(self.begin_timestamp? / 1000).ok()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityType {
    /// Type key (e.g., "running", "cycling", "strength_training")
    pub type_key: String,
    #[serde(default)]
    pub type_id: Option<u64>,
    #[serde(default)]
    pub parent_type_id: Option<u64>,
    #[serde(default)]
    pub is_hidden: Option<bool>,
}

/// Full activity details returned from the activity endpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityDetails {
    pub activity_id: u64,
    #[serde(default)]
    pub activity_name: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub start_time_local: Option<String>,
    #[serde(default)]
    pub start_time_gmt: Option<String>,
    #[serde(default)]
    pub activity_type: Option<ActivityType>,
    /// Summary metrics (distance, duration, effort, etc.)
    #[serde(default, rename = "summaryDTO")]
    pub summary_dto: Option<serde_json::Value>,
    #[serde(default)]
    pub location_name: Option<String>,
    #[serde(default, rename = "timeZoneUnitDTO")]
    pub time_zone_unit_dto: Option<serde_json::Value>,
    #[serde(default, rename = "metadataDTO")]
    pub metadata_dto: Option<serde_json::Value>,
    /// Catch-all for unknown fields
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Body of an activity update, which only changes the fields it carries
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityDescriptionUpdate<'a> {
    pub activity_id: u64,
    pub description: &'a str,
}

/// Body of an update of the perceived effort and feeling of an activity, which only changes the
/// fields it carries
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEffortUpdate {
    pub activity_id: u64,
    #[serde(rename = "summaryDTO")]
    pub summary_dto: ActivityEffortSummary,
}

/// Effort fields of an activity summary, in the FIT scale (RPE × 10, feeling × 25). `None` leaves
/// a field untouched and `Some(None)` clears it.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEffortSummary {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_workout_rpe: Option<Option<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_workout_feel: Option<Option<u8>>,
}

/// Sets of a strength activity, as both read from and written back to the exercise sets endpoint
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseSets {
    pub activity_id: u64,
    pub exercise_sets: Vec<ExerciseSet>,
    /// Catch-all for unknown fields, sent back untouched on update
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Kind of an exercise set. The set types are an open list, so unknown ones are kept as they came.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExerciseSetType {
    Active,
    Rest,
    #[serde(untagged)]
    Other(String),
}

/// Set of a strength activity. The update replaces every set, so the fields not modelled here
/// (velocity, power and range of motion metrics) are kept in `extra` to be sent back as they came.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseSet {
    /// Exercise candidates, with the probability of each. A user pick is a single one at 100.
    #[serde(default)]
    pub exercises: Vec<ExerciseCandidate>,
    /// Seconds
    pub duration: Option<f64>,
    pub repetition_count: Option<u16>,
    /// Grams
    pub weight: Option<f64>,
    pub set_type: ExerciseSetType,
    /// Local time without zone, such as `2026-11-09T09:53:29.0`
    pub start_time: Option<String>,
    pub wkt_step_index: Option<u16>,
    /// Index of the `set` message in the FIT file
    pub message_index: Option<u16>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Exercise a set may be of
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseCandidate {
    pub category: String,
    pub name: Option<String>,
    pub probability: f64,
}

/// Weight range response returned from the weight service
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightRange {
    #[serde(default)]
    pub date_weight_list: Vec<WeightEntry>,
}

/// Weight / body composition measurement
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightEntry {
    #[serde(default)]
    pub sample_pk: Option<u64>,
    /// Calendar date (YYYY-MM-DD)
    #[serde(default)]
    pub calendar_date: Option<String>,
    /// Measurement timestamp in local time (epoch milliseconds)
    #[serde(default)]
    pub date: Option<i64>,
    /// Measurement timestamp in GMT (epoch milliseconds)
    #[serde(default, rename = "timestampGMT")]
    pub timestamp_gmt: Option<i64>,
    /// Weight in grams
    #[serde(default)]
    pub weight: Option<f64>,
    #[serde(default)]
    pub bmi: Option<f64>,
    /// Body fat percentage
    #[serde(default)]
    pub body_fat: Option<f64>,
    /// Body water percentage
    #[serde(default)]
    pub body_water: Option<f64>,
    /// Bone mass in grams
    #[serde(default)]
    pub bone_mass: Option<f64>,
    /// Muscle mass in grams
    #[serde(default)]
    pub muscle_mass: Option<f64>,
    #[serde(default)]
    pub physique_rating: Option<f64>,
    #[serde(default)]
    pub visceral_fat: Option<f64>,
    #[serde(default)]
    pub metabolic_age: Option<f64>,
    #[serde(default)]
    pub source_type: Option<String>,
}

/// Workout entry returned from the workout list and create endpoints
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkoutSummary {
    pub workout_id: u64,
    pub workout_name: String,
    /// Creation time in seconds since the epoch
    #[serde(default, deserialize_with = "gmt_timestamp")]
    pub created_date: Option<u32>,
}

/// Parses a zoneless date such as `2026-10-25T09:57:05.0` that Connect gives in GMT.
fn gmt_timestamp<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u32>, D::Error> {
    let Some(date) = Option::<String>::deserialize(deserializer)? else {
        return Ok(None);
    };

    let date =
        NaiveDateTime::parse_from_str(&date, "%Y-%m-%dT%H:%M:%S%.f").map_err(D::Error::custom)?;
    u32::try_from(Utc.from_utc_datetime(&date).timestamp())
        .map(Some)
        .map_err(D::Error::custom)
}

/// Body of a workout schedule request
#[derive(Debug, Clone, Serialize)]
pub struct WorkoutScheduleRequest {
    pub date: NaiveDate,
}

/// Workout scheduled on a calendar day, returned from the schedule and schedule export endpoints
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkoutSchedule {
    pub workout_schedule_id: u64,
    pub calendar_date: NaiveDate,
    #[serde(default)]
    pub workout: Option<ScheduledWorkout>,
}

/// Workout of a schedule
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduledWorkout {
    pub workout_id: u64,
    #[serde(default)]
    pub workout_name: Option<String>,
}

/// Workouts scheduled in the window Connect picks from the requested start date
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkoutScheduleExport {
    #[serde(default, rename = "workoutScheduleDTOList")]
    pub workout_schedules: Vec<WorkoutSchedule>,
    pub start_calendar_date: NaiveDate,
    pub end_calendar_date: NaiveDate,
}

/// Entry of the device message queue, which Connect delivers on the device's next sync
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceMessage<'a> {
    pub device_id: u64,
    pub message_url: String,
    pub message_type: &'a str,
    pub message_name: &'a str,
    pub group_name: Option<&'a str>,
    pub priority: u8,
    pub file_type: &'a str,
    pub meta_data_id: u64,
}

/// Settings of the user, from the user profile endpoint. Only what the app uses
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserSettings {
    pub user_data: UserSettingsData,
}

/// Personal data of the user, each `None` if not given
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UserSettingsData {
    /// `MALE` or `FEMALE`
    pub gender: Option<String>,
    /// In centimeters
    pub height: Option<f64>,
    /// As `YYYY-MM-DD`
    pub birth_date: Option<String>,
}

/// Response of the activity upload endpoint
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadResponse {
    pub detailed_import_result: ImportResult,
}

/// Outcome of an activity upload: the activities created, and those rejected (a duplicate is
/// rejected with the id of the activity Connect already has)
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    #[serde(default)]
    pub successes: Vec<ImportEntry>,
    #[serde(default)]
    pub failures: Vec<ImportEntry>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportEntry {
    #[serde(default)]
    pub internal_id: Option<u64>,
}

impl UploadResponse {
    /// Id of the Connect activity holding the upload: the one created, or the one it duplicates.
    /// `None` while Connect is still processing the file.
    pub fn activity_id(&self) -> Option<u64> {
        let result = &self.detailed_import_result;
        result
            .successes
            .iter()
            .chain(&result.failures)
            .find_map(|entry| entry.internal_id)
    }
}

/// Daily summaries of a range of days (v2 endpoint)
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DailySummaries {
    #[serde(deserialize_with = "null_default")]
    pub data: Vec<DailySummary>,
}

/// Totals of one day
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DailySummary {
    /// As `YYYY-MM-DD`
    #[serde(deserialize_with = "null_default")]
    pub calendar_date: String,
    #[serde(deserialize_with = "null_default")]
    pub movement: SummaryMovement,
    #[serde(deserialize_with = "null_default")]
    pub heart_rate: SummaryHeartRate,
    #[serde(deserialize_with = "null_default")]
    pub intensity_minutes: SummaryIntensityMinutes,
    #[serde(deserialize_with = "null_default")]
    pub stress: SummaryStress,
    #[serde(deserialize_with = "null_default")]
    pub calories: SummaryCalories,
}

/// Calories of the day, in kcal
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SummaryCalories {
    /// Eaten, as logged
    pub consumed_value: Option<f64>,
    pub burned_active: Option<f64>,
    /// Resting and active
    pub burned_total: Option<f64>,
}

/// Food logged in one day
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NutritionLog {
    /// As `YYYY-MM-DD`
    #[serde(deserialize_with = "null_default")]
    pub meal_date: String,
    #[serde(deserialize_with = "null_default")]
    pub daily_nutrition_content: NutritionContent,
    #[serde(deserialize_with = "null_default")]
    pub daily_nutrition_goals: NutritionGoals,
    #[serde(deserialize_with = "null_default")]
    pub meal_details: Vec<MealDetails>,
}

/// A meal of a day with the food logged in it
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MealDetails {
    #[serde(deserialize_with = "null_default")]
    pub meal: NutritionMeal,
    #[serde(deserialize_with = "null_default")]
    pub meal_nutrition_content: NutritionContent,
    #[serde(deserialize_with = "null_default")]
    pub meal_nutrition_goals: NutritionGoals,
    #[serde(deserialize_with = "null_default")]
    pub logged_foods: Vec<LoggedFoodEntry>,
}

/// What to eat in a day or a meal, each missing without a goal: as set up and adjusted to the
/// activity of the day
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NutritionGoals {
    #[serde(flatten)]
    pub base: NutritionContent,
    pub adjusted_calories: Option<f64>,
    pub adjusted_protein: Option<f64>,
    pub adjusted_carbs: Option<f64>,
    pub adjusted_fat: Option<f64>,
}

/// A meal as set up by the user
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NutritionMeal {
    pub meal_id: u64,
    #[serde(deserialize_with = "null_default")]
    pub meal_name: String,
    /// Hours of the meal as `HH:MM:SS`, missing in those the user added
    pub start_time: Option<String>,
    pub end_time: Option<String>,
}

/// A food logged, or some calories without one
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LoggedFoodEntry {
    #[serde(deserialize_with = "null_default")]
    pub log_id: String,
    pub log_timestamp: Option<String>,
    pub log_category: Option<String>,
    pub meal_time: Option<String>,
    pub serving_qty: Option<f64>,
    /// Missing without a food, or without its id: see [`Self::food`]
    pub food_meta_data: Option<FoodMetaData>,
    /// Of one serving
    #[serde(deserialize_with = "null_default")]
    pub nutrition_content: FoodContent,
    /// Name of the calories added without a food
    pub name: Option<String>,
    pub custom_meal_id: Option<serde_json::Value>,
}

impl LoggedFoodEntry {
    /// The food logged, `None` for what was added without one (quick add).
    pub fn food(&self) -> Option<&FoodMetaData> {
        self.food_meta_data
            .as_ref()
            .filter(|food| !food.food_id.is_empty())
    }
}

/// What identifies a food
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FoodMetaData {
    /// Empty in what was logged without a food
    #[serde(deserialize_with = "null_default")]
    pub food_id: String,
    #[serde(deserialize_with = "null_default")]
    pub food_name: String,
    pub brand_name: Option<String>,
    /// `FATSECRET`, or `GARMIN` for those of the user
    #[serde(deserialize_with = "null_default")]
    pub source: String,
    pub region_code: Option<String>,
    pub language_code: Option<String>,
}

/// A serving of a food
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FoodContent {
    pub serving_id: Option<String>,
    pub serving_unit: Option<String>,
    pub number_of_units: Option<f64>,
    #[serde(flatten)]
    pub nutrients: NutritionContent,
}

/// Settings of the food log
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NutritionSettings {
    pub region_code: Option<String>,
    pub language_code: Option<String>,
}

/// Change to the food logged on a day
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoodLogRequest {
    pub meal_date: NaiveDate,
    pub food_log_items: Vec<FoodLogItem>,
}

/// A food to log, or already logged to change it
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoodLogItem {
    /// `None` for a new one
    pub log_id: Option<String>,
    /// In UTC, with milliseconds
    pub log_timestamp: String,
    pub log_source: &'static str,
    pub log_category: String,
    /// As `HH:MM:SS`
    pub meal_time: Option<String>,
    /// `ADD` or `UPDATE`
    pub action: &'static str,
    pub meal_id: u64,
    pub food_id: String,
    pub serving_id: String,
    pub source: String,
    pub region_code: Option<String>,
    pub language_code: Option<String>,
    pub serving_qty: f64,
    pub custom_meal_id: Option<serde_json::Value>,
}

/// Food logged on a day to log again in the meal of another one
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoodCopyRequest {
    pub action: &'static str,
    pub from: NaiveDate,
    pub to: [NaiveDate; 1],
    pub food_log_items: Vec<FoodCopyItem>,
    pub target_meal_id: u64,
    /// As `HH:MM:SS`
    pub target_meal_time: String,
}

/// What was logged as `log_id`, to copy it
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoodCopyItem {
    pub log_id: String,
    /// In UTC, with milliseconds
    pub log_timestamp: String,
    pub log_source: &'static str,
    pub log_category: String,
    /// As `HH:MM:SS`
    pub meal_time: String,
}

/// Calories to log on a day without a food
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickAddRequest {
    pub meal_date: NaiveDate,
    pub quick_add_items: [QuickAddItem; 1],
}

/// Some calories to log, with their macronutrients in grams if known
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickAddItem {
    pub name: Option<String>,
    /// Always `None`: they can only be added
    pub log_id: Option<String>,
    /// In UTC, with milliseconds
    pub log_timestamp: String,
    pub log_source: &'static str,
    pub log_category: &'static str,
    /// As `HH:MM:SS`
    pub meal_time: String,
    pub meal_id: u64,
    pub action: &'static str,
    pub calories: u32,
    pub carbs: Option<f64>,
    pub protein: Option<f64>,
    pub fat: Option<f64>,
}

/// A food to mark as a favorite, with the serving to suggest
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteFoodRequest {
    pub food_id: String,
    pub serving_id: String,
    pub source: String,
    pub serving_qty: f64,
    pub region_code: Option<String>,
    pub language_code: Option<String>,
}

/// A recipe to create, or already in Connect to change it
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecipeRequest {
    /// Both missing in a new one
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipe_id: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub food_id: Option<String>,
    pub recipe_name: String,
    #[serde(rename = "yield")]
    pub servings: f64,
    pub serving_unit: String,
    /// These two may be missing in a new one, and are null to remove them from another
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand_name: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<serde_json::Value>,
    pub region_code: Option<String>,
    pub language_code: Option<String>,
    pub ingredients: Vec<RecipeIngredientItem>,
}

/// An ingredient of a recipe
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecipeIngredientItem {
    pub food_id: String,
    pub serving_id: String,
    pub serving_qty: f64,
    pub food_source: String,
    pub region_code: Option<String>,
    pub language_code: Option<String>,
    /// To take it out of the recipe
    pub delete_ingredient: bool,
}

/// Totals of the food logged in one day, empty without any
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NutritionContent {
    /// In kcal
    pub calories: Option<f64>,
    /// In grams; missing when the calories come from MyFitnessPal
    pub protein: Option<f64>,
    pub carbs: Option<f64>,
    pub fat: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SummaryMovement {
    #[serde(deserialize_with = "null_default")]
    pub steps: SummarySteps,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SummarySteps {
    pub value: Option<f64>,
    /// The one of that day: it may be adjusted daily
    pub goal: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SummaryValue {
    pub value: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SummaryHeartRate {
    pub resting_value: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SummaryIntensityMinutes {
    pub moderate: Option<f64>,
    pub vigorous: Option<f64>,
}

/// Stress of the day; negative levels mean not enough data
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SummaryStress {
    pub avg_level: Option<f64>,
}

/// Sleep of the night ending on a day
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SleepSummary {
    /// As `YYYY-MM-DD`, the day of waking up
    #[serde(deserialize_with = "null_default")]
    pub calendar_date: String,
    pub sleep_time_seconds: Option<f64>,
    pub deep_sleep_seconds: Option<f64>,
    pub light_sleep_seconds: Option<f64>,
    pub rem_sleep_seconds: Option<f64>,
    pub awake_sleep_seconds: Option<f64>,
    pub avg_sleep_stress: Option<f64>,
    /// Start of the sleep, epoch milliseconds
    #[serde(rename = "sleepStartTimestampGMT")]
    pub sleep_start_timestamp_gmt: Option<i64>,
    /// End of the sleep, epoch milliseconds
    #[serde(rename = "sleepEndTimestampGMT")]
    pub sleep_end_timestamp_gmt: Option<i64>,
    #[serde(deserialize_with = "null_default")]
    pub sleep_scores: SleepScores,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SleepScores {
    #[serde(deserialize_with = "null_default")]
    pub overall: SummaryValue,
}

/// HRV summaries of a range of days
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HrvSummaries {
    #[serde(deserialize_with = "null_default")]
    pub hrv_summaries: Vec<HrvSummary>,
}

/// HRV of the night ending on a day, with the baseline of the user
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HrvSummary {
    /// As `YYYY-MM-DD`
    #[serde(deserialize_with = "null_default")]
    pub calendar_date: String,
    pub last_night_avg: Option<f64>,
    pub baseline: Option<HrvBaseline>,
}

/// Range of the balanced HRV of the user, in ms
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HrvBaseline {
    pub balanced_low: Option<f64>,
    pub balanced_upper: Option<f64>,
}

/// Body Battery of one day
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BodyBatteryReport {
    /// As `YYYY-MM-DD`
    #[serde(deserialize_with = "null_default")]
    pub date: String,
    pub charged: Option<f64>,
    pub drained: Option<f64>,
    /// `[epoch milliseconds, level]` pairs where the level changed; either may be null
    #[serde(deserialize_with = "null_default")]
    pub body_battery_values_array: Vec<Vec<Option<f64>>>,
}

/// Deserializes a null as the default value: `serde(default)` only covers missing fields, and
/// Connect sends null for those it has no value for.
fn null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}
