//! The tools on the food logged in Garmin Connect and its food database, with Connect+. None of it is
//! stored: the foods found are only remembered while the conversation lasts, to log them.

use rmcp::{
    ErrorData as McpError, handler::server::wrapper::Parameters, model::CallToolResult, schemars,
    tool, tool_router,
};
use serde::{Deserialize, Serialize};
use serde_json::json as value;
use tauri::{AppHandle, Manager};

use crate::{
    ConnectHandle,
    dao::body::nutrition::Nutrition,
    dto::foods::{
        CustomFoodValues, CustomMeal, Food, FoodDay, FoodMeal, FoodNutrients, FoodServing,
        LoggedFood, OtherNutrients, RecipeIngredient,
    },
    garmin::connect::client::NutritionLog,
    logic::garmin,
    mcp::{
        confirm::{Change, NONE, bold, detail},
        output::{Units, date, parse_date},
        server::{CoachServer, declined, failed, internal, invalid, json},
    },
    utils::{time::today_local_midnight, translations::translate_and_replace},
};

/// Most units of a food that can be logged, as in the app.
const MAX_AMOUNT: f64 = 10_000.0;

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct FoodLogParams {
    /// The day, as YYYY-MM-DD. Defaults to today
    date: Option<String>,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(super) struct SearchFoodsParams {
    /// Name of the food, with its brand if known, in the language of the user, or only the digits of
    /// its barcode if they give it. Only that: nothing about the user
    query: String,
    /// Results to skip, to get the next page: the `nextStart` of the previous one
    start: Option<u32>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct UsualFoodsParams {
    /// The day, as YYYY-MM-DD. Defaults to today
    date: Option<String>,
    /// Id of the meal, from `get_food_log`
    meal_id: u64,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct LogFoodParams {
    /// The day, as YYYY-MM-DD. Defaults to today
    date: Option<String>,
    /// Id of the meal, from `get_food_log`
    meal_id: u64,
    /// Id of the food, from `search_foods`, `get_usual_foods` or `get_custom_foods`
    food_id: String,
    /// Id of one of the servings of the food
    serving_id: String,
    /// Amount eaten, in the unit of the serving: 200 for 200 g with a serving in g, whatever its
    /// `units`; 2 for 200 g with one whose unit is "100g"
    amount: f64,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct CreateFoodParams {
    name: String,
    brand: Option<String>,
    /// Unit of the serving, such as `g` or `ml`
    unit: String,
    /// Units of the serving all the figures are for: 100 for those per 100 g
    units: f64,
    /// In kcal
    calories: f64,
    /// In grams
    protein: Option<f64>,
    /// In grams
    carbs: Option<f64>,
    /// In grams
    fat: Option<f64>,
    /// The rest the user tells, if any
    #[serde(default)]
    other: OtherNutrients,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct LogCustomMealParams {
    /// The day, as YYYY-MM-DD. Defaults to today
    date: Option<String>,
    /// Id of the meal of the day to log it in, from `get_food_log`
    meal_id: u64,
    /// Id of the meal of the user, from `get_custom_meals`
    custom_meal_id: u64,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
struct MealFoodParams {
    /// Id of the food, from `search_foods`, `get_usual_foods` or `get_custom_foods`
    food_id: String,
    /// Id of one of the servings of the food
    serving_id: String,
    /// In the unit of the serving, as in `log_food`
    amount: f64,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct CreateCustomMealParams {
    name: String,
    /// Its foods. Leave it out to take those of `fromMealId`
    foods: Option<Vec<MealFoodParams>>,
    /// Id of a meal of a day, from `get_food_log`, to take the foods logged in it instead of `foods`
    from_meal_id: Option<u64>,
    /// The day of `fromMealId`, as YYYY-MM-DD. Defaults to today
    from_date: Option<String>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct UpdateFoodParams {
    /// The day, as YYYY-MM-DD. Defaults to today
    date: Option<String>,
    /// Id of the food logged, from `get_food_log`
    log_id: String,
    /// The right amount, in the unit it is logged in
    amount: f64,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct DeleteFoodParams {
    /// The day, as YYYY-MM-DD. Defaults to today
    date: Option<String>,
    /// Id of the food logged, from `get_food_log`
    log_id: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct CopyMealParams {
    /// The day to copy from, as YYYY-MM-DD. Defaults to today
    from_date: Option<String>,
    /// Id of the meal to copy, from `get_food_log`
    from_meal_id: u64,
    /// The day to copy to, as YYYY-MM-DD. Defaults to today
    to_date: Option<String>,
    /// Id of the meal to copy it to, from `get_food_log` of that day
    to_meal_id: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NutrientsOut {
    #[serde(skip_serializing_if = "Option::is_none")]
    calories_kcal: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    protein_g: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    carbs_g: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fat_g: Option<f64>,
}

impl From<&FoodNutrients> for NutrientsOut {
    fn from(n: &FoodNutrients) -> Self {
        let round = |value: Option<f64>| value.map(|v| (v * 10.0).round() / 10.0);
        Self {
            calories_kcal: round(n.calories),
            protein_g: round(n.protein),
            carbs_g: round(n.carbs),
            fat_g: round(n.fat),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ServingOut {
    serving_id: String,
    unit: String,
    units: f64,
    #[serde(flatten)]
    nutrients: NutrientsOut,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FoodOut {
    food_id: String,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    brand: Option<String>,
    servings: Vec<ServingOut>,
}

impl From<&Food> for FoodOut {
    fn from(food: &Food) -> Self {
        Self {
            food_id: food.id.clone(),
            name: food.name.clone(),
            brand: food.brand.clone(),
            servings: food
                .servings
                .iter()
                .map(|s| ServingOut {
                    serving_id: s.id.clone(),
                    unit: s.unit.clone(),
                    units: s.units,
                    nutrients: (&s.nutrients).into(),
                })
                .collect(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LoggedFoodOut {
    log_id: String,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    brand: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    unit: Option<String>,
    #[serde(flatten)]
    nutrients: NutrientsOut,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MealOut {
    meal_id: u64,
    name: String,
    eaten: NutrientsOut,
    goals: NutrientsOut,
    foods: Vec<LoggedFoodOut>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FoodDayOut {
    date: String,
    goals: NutrientsOut,
    /// The user entered the macros of the day by hand, which the app shows instead of those logged
    macros_entered: bool,
    meals: Vec<MealOut>,
}

impl FoodDayOut {
    pub(crate) fn new(day: u32, food: &FoodDay, macros_entered: bool) -> Self {
        Self {
            date: date(day),
            goals: (&food.goals).into(),
            macros_entered,
            meals: food
                .meals
                .iter()
                .map(|meal| MealOut {
                    meal_id: meal.id,
                    name: meal.name.clone(),
                    eaten: (&meal.nutrients).into(),
                    goals: (&meal.goals).into(),
                    foods: meal
                        .foods
                        .iter()
                        .map(|food| LoggedFoodOut {
                            log_id: food.log_id.clone(),
                            name: food.name.clone(),
                            brand: food.brand.clone(),
                            amount: food.serving.as_ref().map(|s| units_of(s, food.quantity)),
                            unit: food.serving.as_ref().map(|s| s.unit.clone()),
                            nutrients: (&food.nutrients).into(),
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

/// Units, like the grams, that `quantity` servings are.
fn units_of(serving: &FoodServing, quantity: f64) -> f64 {
    (quantity * serving.units * 100.0).round() / 100.0
}

/// Servings that `amount` units of `serving` are, if it's a valid amount.
pub(crate) fn servings_of(serving: &FoodServing, amount: f64) -> Result<f64, String> {
    if amount > 0.0 && amount <= MAX_AMOUNT {
        Ok(amount / serving.units)
    } else {
        Err(format!("The amount must be over 0 and up to {MAX_AMOUNT}"))
    }
}

/// `amount` units of `serving` as the app shows them, such as "60 g" or "2 × 100g".
pub(crate) fn amount_text(serving: &FoodServing, amount: f64) -> String {
    let by = if serving.unit.starts_with(|c: char| c.is_ascii_digit()) {
        "× "
    } else {
        ""
    };
    format!("{} {by}{}", (amount * 100.0).round() / 100.0, serving.unit)
}

fn full_name(name: &str, brand: Option<&str>) -> String {
    match brand {
        Some(brand) => format!("{name} ({brand})"),
        None => name.to_string(),
    }
}

/// Name of what was logged as the app shows it.
fn logged_name(units: &Units, food: &LoggedFood) -> String {
    if food.name.is_empty() {
        units.text("quick_calories")
    } else {
        full_name(&food.name, food.brand.as_deref())
    }
}

/// Name of the meal as the app shows it.
fn meal_name(units: &Units, meal: &FoodMeal) -> String {
    match meal.name.as_str() {
        "BREAKFAST" => units.text("meal_breakfast"),
        "LUNCH" => units.text("meal_lunch"),
        "DINNER" => units.text("meal_dinner"),
        "SNACKS" => units.text("meal_snacks"),
        name => name.to_string(),
    }
}

/// What `quantity` servings have, each with the key of its name.
fn nutrient_texts(of: &FoodNutrients, quantity: f64) -> [(&'static str, Option<String>); 4] {
    let text =
        |value: Option<f64>, unit: &str| value.map(|v| format!("{:.0} {unit}", v * quantity));
    [
        ("calories", text(of.calories, "kcal")),
        ("protein", text(of.protein, "g")),
        ("carbs", text(of.carbs, "g")),
        ("fat", text(of.fat, "g")),
    ]
}

/// What was logged as `food`, `None` without a food.
fn logged_portion(food: &LoggedFood) -> Option<RecipeIngredient> {
    let of = food.food.clone()?;
    Some(RecipeIngredient {
        serving: of.servings.first()?.id.clone(),
        quantity: food.quantity,
        food: of,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MealFoodOut {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    brand: Option<String>,
    amount: f64,
    unit: String,
}

/// The serving `item` is measured in.
fn serving_of(item: &RecipeIngredient) -> Option<&FoodServing> {
    item.food.servings.iter().find(|s| s.id == item.serving)
}

/// What `foods` have together, each `None` when none of them tells it.
pub(crate) fn total_nutrients(foods: &[RecipeIngredient]) -> FoodNutrients {
    let total = |of: fn(&FoodNutrients) -> Option<f64>| {
        foods
            .iter()
            .filter_map(|item| Some(of(&serving_of(item)?.nutrients)? * item.quantity))
            .reduce(|a, b| a + b)
    };
    FoodNutrients {
        calories: total(|n| n.calories),
        protein: total(|n| n.protein),
        carbs: total(|n| n.carbs),
        fat: total(|n| n.fat),
    }
}

/// `foods` with their amounts and what they have together.
fn meal_changes(units: &Units, foods: &[RecipeIngredient]) -> Vec<Change> {
    let mut changes: Vec<_> = foods
        .iter()
        .map(|item| {
            Change::added(
                full_name(&item.food.name, item.food.brand.as_deref()),
                serving_of(item).map_or_else(
                    || NONE.to_string(),
                    |s| amount_text(s, units_of(s, item.quantity)),
                ),
            )
        })
        .collect();
    changes.extend(
        nutrient_texts(&total_nutrients(foods), 1.0)
            .into_iter()
            .filter_map(|(key, text)| Some(Change::added(units.text(key), text?))),
    );
    changes
}

/// All that `food` has, with its figures as they are.
fn custom_food_changes(units: &Units, food: &CustomFoodValues) -> Vec<Change> {
    let number = |value: f64| (value * 100.0).round() / 100.0;
    let of = &food.nutrients;
    let main = [
        ("calories", "kcal", of.calories),
        ("protein", "g", of.protein),
        ("carbs", "g", of.carbs),
        ("fat", "g", of.fat),
    ];
    [
        Change::added(
            units.text("food"),
            full_name(&food.name, food.brand.as_deref()),
        ),
        Change::added(
            units.text("food_serving"),
            format!("{} {}", number(food.units), food.unit),
        ),
    ]
    .into_iter()
    .chain(
        main.into_iter()
            .chain(food.other.values())
            .filter_map(|(key, unit, value)| {
                let text = format!("{} {unit}", number(value?));
                Some(Change::added(units.text(key), text))
            }),
    )
    .collect()
}

/// The day `text` tells, today by default.
fn day_of(text: &Option<String>) -> Result<u32, McpError> {
    let today = today_local_midnight().unwrap_or_default();
    let day = match text {
        Some(day) => parse_date(day).map_err(invalid)?,
        None => today,
    };
    if day > today {
        return Err(invalid(format!("{} is yet to come", date(day))));
    }
    Ok(day)
}

/// The meal `id` of `day`.
fn find_meal(day: &FoodDay, id: u64) -> Result<&FoodMeal, McpError> {
    day.meals
        .iter()
        .find(|m| m.id == id)
        .ok_or_else(|| invalid("Unknown meal: get it from `get_food_log`".into()))
}

/// The food logged as `log_id` in `day`, with its meal.
fn find_logged<'a>(
    day: &'a FoodDay,
    log_id: &str,
) -> Result<(&'a FoodMeal, &'a LoggedFood), McpError> {
    day.meals
        .iter()
        .find_map(|meal| Some((meal, meal.foods.iter().find(|f| f.log_id == log_id)?)))
        .ok_or_else(|| invalid(format!("Nothing is logged as {log_id} that day")))
}

impl CoachServer {
    /// Connect, if the user is logged in.
    fn food_connect(&self) -> Result<ConnectHandle, McpError> {
        let connect = self.app.state::<ConnectHandle>().inner().clone();
        if connect.logged_user().is_none() {
            return Err(invalid(
                "The user is not logged in to Garmin Connect: they log in from their profile in \
                 the app"
                    .into(),
            ));
        }
        Ok(connect)
    }

    async fn food_day(&self, day: u32) -> Result<FoodDay, McpError> {
        garmin::get_food_day(&self.pool, &self.food_connect()?, &self.app, day)
            .await
            .map_err(failed)?
            .ok_or_else(|| {
                invalid(
                    "The food log isn't available: it needs Garmin Connect+, with its food log set \
                     up, and an internet connection"
                        .into(),
                )
            })
    }

    /// Updates the totals of `day` after a change to its food and tells the views to reload.
    /// `log` is its food log after it, if known.
    async fn food_changed(
        &self,
        app: &AppHandle,
        day: u32,
        log: Option<NutritionLog>,
    ) -> Result<(), McpError> {
        if let Some(log) = log {
            garmin::show_food_log(&self.pool, app, day, log).await;
        } else {
            // The change is made: if the totals can't be updated now, the next sync does
            let _ = garmin::get_food_day(&self.pool, &self.food_connect()?, app, day).await;
        }
        self.changed(app).await;
        Ok(())
    }

    /// The food `id`, if the tools found it.
    fn known_food(&self, id: &str) -> Result<Food, McpError> {
        self.foods.lock().unwrap().get(id).cloned().ok_or_else(|| {
            invalid(format!(
                "Unknown food {id}: get it from `search_foods`, `get_usual_foods` or `get_custom_foods` \
                 first"
            ))
        })
    }

    /// `amount` units of the serving `serving` of the food `food`, if the tools found it.
    fn food_portion(
        &self,
        food: &str,
        serving: &str,
        amount: f64,
    ) -> Result<RecipeIngredient, McpError> {
        let food = self.known_food(food)?;
        let chosen = food
            .servings
            .iter()
            .find(|s| s.id == serving)
            .ok_or_else(|| invalid(format!("{} has no such serving", food.name)))?;
        Ok(RecipeIngredient {
            quantity: servings_of(chosen, amount).map_err(invalid)?,
            serving: serving.to_string(),
            food,
        })
    }

    /// Remembers `foods`, to log them later, and returns them as the model gets them.
    fn remember_foods(&self, foods: Vec<Food>) -> Vec<FoodOut> {
        let out = foods.iter().map(FoodOut::from).collect();
        self.foods
            .lock()
            .unwrap()
            .extend(foods.into_iter().map(|food| (food.id.clone(), food)));
        out
    }
}

#[tool_router(router = foods_router, vis = "pub(crate)")]
impl CoachServer {
    #[tool(
        annotations(read_only_hint = true),
        description = "The meals of a day with the food the user logged in Garmin Connect+, food by \
                       food, and what they aim to eat in the day and in each meal, adjusted to their activity. \
                       Use it to tell what they eat, where their macronutrients come from or what is left for \
                       the day; for the totals of several days, use `get_health`. A meal is named \
                       BREAKFAST, LUNCH, DINNER, SNACKS or as the user called it. With macrosEntered, \
                       the user entered the macronutrients of the day by hand, and the app shows those \
                       instead. Needs the user logged in to Connect in the app and Connect+."
    )]
    async fn get_food_log(
        &self,
        Parameters(params): Parameters<FoodLogParams>,
    ) -> Result<CallToolResult, McpError> {
        let day = day_of(&params.date)?;
        let food = self.food_day(day).await?;
        let macros_entered = self
            .pool
            .run_in_connection(async move |conn| {
                Ok(Nutrition::get_by_range(conn, Some((day, day))).await?)
            })
            .await
            .map_err(internal)?
            .iter()
            .any(Nutrition::macros_entered);
        json(&FoodDayOut::new(day, &food, macros_entered))
    }

    #[tool(
        annotations(read_only_hint = true),
        description = "Searches the food database of Garmin Connect+, to log a food or know what it has. \
                       It isn't an internet search, so it needs no permission. The calories and \
                       macronutrients of each serving are those of `units` of its `unit`: 100 of g, for example. The data comes from \
                       other users too: prefer the foods whose figures are plausible."
    )]
    async fn search_foods(
        &self,
        Parameters(params): Parameters<SearchFoodsParams>,
    ) -> Result<CallToolResult, McpError> {
        let query = params.query.trim();
        if query.is_empty() {
            return Err(invalid("Nothing to search".into()));
        }
        let start = params.start.unwrap_or(0);
        let page = self
            .food_connect()?
            .search_foods(query, start)
            .await
            .map_err(internal)?;
        let next = (page.more && page.count > 0).then_some(start + page.count);
        json(&value!({ "foods": self.remember_foods(page.foods), "nextStart": next }))
    }

    #[tool(
        annotations(read_only_hint = true),
        description = "The foods the user logged lately in a meal and their favorites in Garmin Connect+, \
                       as `search_foods` gives them. Look here first for a food they \
                       name without a brand, as it's likely the one they usually have."
    )]
    async fn get_usual_foods(
        &self,
        Parameters(params): Parameters<UsualFoodsParams>,
    ) -> Result<CallToolResult, McpError> {
        let day = day_of(&params.date)?;
        let usual = garmin::get_usual_foods(&self.food_connect()?, day, params.meal_id)
            .await
            .map_err(failed)?;
        json(&value!({
            "recent": self.remember_foods(usual.recent),
            "favorites": self.remember_foods(usual.favorites.foods),
        }))
    }

    #[tool(
        annotations(read_only_hint = true),
        description = "The foods the user created in Garmin Connect+, as `search_foods` gives them, which doesn't find \
                       them. Look here too for a food they made or that isn't in the database."
    )]
    async fn get_custom_foods(&self) -> Result<CallToolResult, McpError> {
        let foods = garmin::get_custom_foods(&self.settings, &self.food_connect()?)
            .await
            .map_err(failed)?;
        let foods = foods.into_iter().map(|f| f.food).collect();
        json(&value!({ "foods": self.remember_foods(foods) }))
    }

    #[tool(
        description = "Creates in Garmin Connect+ a food of the user, when they ask for it, to log it later with \
                       `log_food`. Only with the figures they give, such as those of its label: never \
                       guess or estimate them, ask for the calories and the serving they are for if missing, and leave \
                       out the rest they don't tell. Check first with `get_custom_foods` that it doesn't exist. It can't be changed \
                       nor deleted from here: the user does it in the app. The user confirms it in the app first. \
                       If it fails, check `get_custom_foods` before trying again, as it may have been created."
    )]
    async fn create_custom_food(
        &self,
        Parameters(params): Parameters<CreateFoodParams>,
    ) -> Result<CallToolResult, McpError> {
        let connect = self.food_connect()?;
        let allowed = garmin::get_custom_food_units(&self.settings, &connect)
            .await
            .map_err(failed)?;
        let unit = params.unit.trim();
        let Some(unit) = allowed.iter().find(|u| u.eq_ignore_ascii_case(unit)) else {
            return Err(invalid(format!(
                "Unknown unit: it must be one of {}",
                allowed.join(", ")
            )));
        };
        let food = garmin::check_custom_food(CustomFoodValues {
            id: None,
            name: params.name,
            brand: params.brand,
            unit: unit.clone(),
            units: params.units,
            nutrients: FoodNutrients {
                calories: Some(params.calories),
                protein: params.protein,
                carbs: params.carbs,
                fat: params.fat,
            },
            other: params.other,
        })
        .map_err(invalid)?;

        let units = self.units();
        let header = translate_and_replace("confirm_custom_food", &[], units.lang);
        let changes = custom_food_changes(&units, &food);
        let Some(app) = self.confirm(detail(&units, header, &changes)).await else {
            return Ok(declined());
        };

        let created = garmin::save_custom_food(&self.settings, &connect, food)
            .await
            .map_err(failed)?;
        self.changed(&app).await;
        // Without it, it has to be asked for to log it
        let food = created.and_then(|food| self.remember_foods(vec![food]).pop());
        json(&value!({ "created": true, "food": food }))
    }

    #[tool(
        annotations(read_only_hint = true),
        description = "The meals the user saved in Garmin Connect+: some foods with a name, to log them at once, \
                       with what each has in all. They aren't the meals of a day, which `get_food_log` gives. \
                       Those without foods have some the app doesn't understand and can't be logged."
    )]
    async fn get_custom_meals(&self) -> Result<CallToolResult, McpError> {
        let meals = garmin::get_custom_meals(&self.settings, &self.food_connect()?)
            .await
            .map_err(failed)?;
        let meals: Vec<_> = meals
            .into_iter()
            .map(|meal| {
                let foods = meal.foods.as_ref().map(|foods| {
                    foods
                        .iter()
                        .filter_map(|item| {
                            let serving = serving_of(item)?;
                            Some(MealFoodOut {
                                name: item.food.name.clone(),
                                brand: item.food.brand.clone(),
                                amount: units_of(serving, item.quantity),
                                unit: serving.unit.clone(),
                            })
                        })
                        .collect::<Vec<_>>()
                });
                let total = meal.foods.as_deref().map(total_nutrients);
                value!({
                    "customMealId": meal.id,
                    "name": meal.name,
                    "foods": foods,
                    "total": total.as_ref().map(NutrientsOut::from),
                })
            })
            .collect();
        json(&value!({ "customMeals": meals }))
    }

    #[tool(
        description = "Logs in Garmin Connect+ all the foods of a meal the user saved, in a meal of a day, when \
                       they say they had it. If they left out some of its food or had another amount, \
                       log its foods with `log_food` instead, or change them after it with \
                       `update_logged_food`. The user confirms it in the app first. If it fails, check \
                       `get_food_log` before trying again, as it may have been logged."
    )]
    async fn log_custom_meal(
        &self,
        Parameters(params): Parameters<LogCustomMealParams>,
    ) -> Result<CallToolResult, McpError> {
        let day = day_of(&params.date)?;
        let connect = self.food_connect()?;
        let custom = garmin::get_custom_meal(&self.settings, &connect, params.custom_meal_id)
            .await
            .map_err(failed)?;
        let log = self.food_day(day).await?;
        let meal = find_meal(&log, params.meal_id)?;

        let units = self.units();
        let header = translate_and_replace(
            "confirm_custom_meal_log",
            &[
                &bold(&custom.name),
                &bold(&meal_name(&units, meal)),
                &bold(&date(day)),
            ],
            units.lang,
        );
        let changes = meal_changes(&units, &custom.foods);
        let Some(app) = self.confirm(detail(&units, header, &changes)).await else {
            return Ok(declined());
        };

        let log = garmin::log_custom_meal(
            &self.settings,
            &connect,
            day,
            meal.id,
            params.custom_meal_id,
            &custom.foods,
        )
        .await
        .map_err(failed)?;
        self.food_changed(&app, day, log).await?;
        json(&value!({ "logged": custom.foods.len(), "date": date(day) }))
    }

    #[tool(
        description = "Saves in Garmin Connect+ some foods as a meal of the user with a name, when they ask for \
                       it, to log them at once later with `log_custom_meal`: either the foods and amounts they tell or \
                       those logged in a meal of a day. It logs nothing. Check first with `get_custom_meals` that it doesn't \
                       exist. It can't be changed nor deleted from here: the user does it in the app. The user \
                       confirms it in the app first. If it fails, check `get_custom_meals` before trying \
                       again, as it may have been created."
    )]
    async fn create_custom_meal(
        &self,
        Parameters(params): Parameters<CreateCustomMealParams>,
    ) -> Result<CallToolResult, McpError> {
        // Calories logged without a food can't be in it
        let mut left_out = 0;
        let foods = match (params.foods, params.from_meal_id) {
            (Some(foods), None) => foods
                .iter()
                .map(|f| self.food_portion(&f.food_id, &f.serving_id, f.amount))
                .collect::<Result<Vec<_>, _>>()?,
            (None, Some(id)) => {
                let log = self.food_day(day_of(&params.from_date)?).await?;
                let meal = find_meal(&log, id)?;
                let foods: Vec<_> = meal.foods.iter().filter_map(logged_portion).collect();
                left_out = meal.foods.len() - foods.len();
                foods
            }
            _ => return Err(invalid("Give either `foods` or `fromMealId`".into())),
        };
        let meal = garmin::check_custom_meal(CustomMeal {
            id: None,
            name: params.name,
            foods,
        })
        .map_err(invalid)?;

        let units = self.units();
        let header = translate_and_replace("confirm_custom_meal", &[&bold(&meal.name)], units.lang);
        let changes = meal_changes(&units, &meal.foods);
        let Some(app) = self.confirm(detail(&units, header, &changes)).await else {
            return Ok(declined());
        };

        let count = meal.foods.len();
        garmin::save_custom_meal(&self.settings, &self.food_connect()?, meal)
            .await
            .map_err(failed)?;
        self.changed(&app).await;
        json(&value!({ "created": true, "foods": count, "leftOutWithoutFood": left_out }))
    }

    #[tool(
        description = "Logs in Garmin Connect+ a food the user ate, one per call. Only what they say they ate, \
                       and in the amount they tell: ask for it if they don't, never guess it. If it isn't \
                       clear which food or meal it is, ask too. With Connect+, prefer it to `save_macros`. The user confirms it in \
                       the app first. If it fails, check `get_food_log` before trying again, as it may \
                       have been logged."
    )]
    async fn log_food(
        &self,
        Parameters(params): Parameters<LogFoodParams>,
    ) -> Result<CallToolResult, McpError> {
        let day = day_of(&params.date)?;
        let portion = self.food_portion(&params.food_id, &params.serving_id, params.amount)?;
        let RecipeIngredient { food, quantity, .. } = &portion;
        let quantity = *quantity;
        let serving = serving_of(&portion).ok_or_else(|| invalid("Unknown serving".into()))?;
        let log = self.food_day(day).await?;
        let meal = find_meal(&log, params.meal_id)?;

        let units = self.units();
        let mut changes = vec![
            Change::added(units.text("meal"), meal_name(&units, meal)),
            Change::added(
                units.text("food"),
                full_name(&food.name, food.brand.as_deref()),
            ),
            Change::added(
                units.text("food_amount"),
                amount_text(serving, params.amount),
            ),
        ];
        changes.extend(
            nutrient_texts(&serving.nutrients, quantity)
                .into_iter()
                .filter_map(|(key, text)| Some(Change::added(units.text(key), text?))),
        );
        let header = translate_and_replace("confirm_food", &[&bold(&date(day))], units.lang);
        let Some(app) = self.confirm(detail(&units, header, &changes)).await else {
            return Ok(declined());
        };

        let log = garmin::log_food(
            &self.settings,
            &self.food_connect()?,
            day,
            meal.id,
            food,
            &serving.id,
            quantity,
        )
        .await
        .map_err(failed)?;
        self.food_changed(&app, day, log).await?;
        json(&value!({ "logged": true, "date": date(day) }))
    }

    #[tool(
        description = "Changes the amount of a food logged in Garmin Connect+, as the user tells it. To \
                       change the food, delete it and log the right one. The user confirms it in the app \
                       first."
    )]
    async fn update_logged_food(
        &self,
        Parameters(params): Parameters<UpdateFoodParams>,
    ) -> Result<CallToolResult, McpError> {
        let day = day_of(&params.date)?;
        let log = self.food_day(day).await?;
        let (_, food) = find_logged(&log, &params.log_id)?;
        let serving = food.serving.as_ref().ok_or_else(|| {
            invalid("Those are calories without a food: they can only be deleted".into())
        })?;
        let quantity = servings_of(serving, params.amount).map_err(invalid)?;
        let current = units_of(serving, food.quantity);
        if current == params.amount {
            return Err(invalid("It has that amount already".into()));
        }

        let units = self.units();
        let mut changes = vec![Change::new(
            units.text("food_amount"),
            amount_text(serving, current),
            amount_text(serving, params.amount),
        )];
        changes.extend(
            nutrient_texts(&serving.nutrients, food.quantity)
                .into_iter()
                .zip(nutrient_texts(&serving.nutrients, quantity))
                .filter_map(|((key, before), (_, after))| {
                    Some(Change::new(units.text(key), before?, after?))
                }),
        );
        let name = bold(&full_name(&food.name, food.brand.as_deref()));
        let header = translate_and_replace(
            "confirm_food_update",
            &[&name, &bold(&date(day))],
            units.lang,
        );
        let Some(app) = self.confirm(detail(&units, header, &changes)).await else {
            return Ok(declined());
        };

        let log = garmin::update_logged_food(
            &self.settings,
            &self.food_connect()?,
            day,
            &food.log_id,
            quantity,
        )
        .await
        .map_err(failed)?;
        self.food_changed(&app, day, log).await?;
        json(&value!({ "updated": true, "date": date(day) }))
    }

    #[tool(
        description = "Logs again in Garmin Connect+ a whole meal, with all its food, in a meal of the same or \
                       another day, after what it already has. Use it when the user had the same as in \
                       another meal; for only some of its food, use `log_food`. The user confirms it in the app \
                       first. If it fails, check `get_food_log` before trying again, as it may have been \
                       copied."
    )]
    async fn copy_meal(
        &self,
        Parameters(params): Parameters<CopyMealParams>,
    ) -> Result<CallToolResult, McpError> {
        let (from, to) = (day_of(&params.from_date)?, day_of(&params.to_date)?);
        if (from, params.from_meal_id) == (to, params.to_meal_id) {
            return Err(invalid("It is the same meal".into()));
        }
        let from_log = self.food_day(from).await?;
        let from_meal = find_meal(&from_log, params.from_meal_id)?;
        if from_meal.foods.is_empty() {
            return Err(invalid("Nothing is logged in that meal".into()));
        }
        let to_log = self.food_day(to).await?;
        let to_meal = find_meal(&to_log, params.to_meal_id)?;

        let units = self.units();
        let mut changes: Vec<_> = from_meal
            .foods
            .iter()
            .map(|food| {
                let amount = food
                    .serving
                    .as_ref()
                    .map(|s| amount_text(s, units_of(s, food.quantity)));
                let [(_, calories), ..] = nutrient_texts(&food.nutrients, 1.0);
                Change::added(
                    logged_name(&units, food),
                    amount.or(calories).unwrap_or_else(|| NONE.to_string()),
                )
            })
            .collect();
        changes.extend(
            nutrient_texts(&from_meal.nutrients, 1.0)
                .into_iter()
                .filter_map(|(key, text)| Some(Change::added(units.text(key), text?))),
        );
        let header = translate_and_replace(
            "confirm_meal_copy",
            &[
                &bold(&meal_name(&units, from_meal)),
                &bold(&date(from)),
                &bold(&meal_name(&units, to_meal)),
                &bold(&date(to)),
            ],
            units.lang,
        );
        let Some(app) = self.confirm(detail(&units, header, &changes)).await else {
            return Ok(declined());
        };

        let log_ids: Vec<_> = from_meal.foods.iter().map(|f| f.log_id.clone()).collect();
        garmin::copy_logged_foods(
            &self.settings,
            &self.food_connect()?,
            from,
            &log_ids,
            to,
            to_meal.id,
        )
        .await
        .map_err(failed)?;
        self.food_changed(&app, to, None).await?;
        json(&value!({ "copied": from_meal.foods.len(), "date": date(to) }))
    }

    #[tool(
        description = "Deletes from Garmin Connect+ a food logged, when the user asks for it. The user \
                       confirms it in the app first."
    )]
    async fn delete_logged_food(
        &self,
        Parameters(params): Parameters<DeleteFoodParams>,
    ) -> Result<CallToolResult, McpError> {
        let day = day_of(&params.date)?;
        let log = self.food_day(day).await?;
        let (meal, food) = find_logged(&log, &params.log_id)?;

        let units = self.units();
        let name = logged_name(&units, food);
        let mut values = vec![
            Change::new(units.text("meal"), meal_name(&units, meal), NONE),
            Change::new(units.text("food"), name, NONE),
        ];
        if let Some(serving) = &food.serving {
            let amount = amount_text(serving, units_of(serving, food.quantity));
            values.push(Change::new(units.text("food_amount"), amount, NONE));
        }
        values.extend(
            nutrient_texts(&food.nutrients, 1.0)
                .into_iter()
                .filter_map(|(key, text)| Some(Change::new(units.text(key), text?, NONE))),
        );
        let header = translate_and_replace("confirm_food_delete", &[&bold(&date(day))], units.lang);
        let Some(app) = self.confirm_deletion(detail(&units, header, &values)).await else {
            return Ok(declined());
        };

        garmin::delete_logged_food(&self.settings, &self.food_connect()?, day, &food.log_id)
            .await
            .map_err(failed)?;
        self.food_changed(&app, day, None).await?;
        json(&value!({ "deleted": true, "date": date(day) }))
    }
}
