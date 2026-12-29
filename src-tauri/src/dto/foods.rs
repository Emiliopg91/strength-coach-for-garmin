//! Food of the database of Garmin Connect and food logged there. None of it is stored.

/// Totals of a meal or of a serving, or the goals of a day or of a meal, each `None` when Connect doesn't tell it.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FoodNutrients {
    /// In kcal
    pub calories: Option<f64>,
    /// In grams
    pub protein: Option<f64>,
    pub carbs: Option<f64>,
    pub fat: Option<f64>,
}

/// A size a food can be measured in, with what one serving has.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FoodServing {
    pub id: String,
    /// Such as `g`, `100g` or `cucharada`
    pub unit: String,
    /// Units in a serving, such as 100 with grams
    pub units: f64,
    pub nutrients: FoodNutrients,
}

/// Some servings of a food.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FoodPortion {
    /// Id of one of the servings of the food
    pub serving: String,
    /// How many of them
    pub quantity: f64,
}

/// A food of the database of Connect.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Food {
    pub id: String,
    pub name: String,
    pub brand: Option<String>,
    /// Database it comes from, needed to log it
    pub source: String,
    pub region: Option<String>,
    pub language: Option<String>,
    /// At least one
    pub servings: Vec<FoodServing>,
    /// What to suggest logging of it, only known in the favorites: what was last logged from the app
    pub last: Option<FoodPortion>,
}

/// A page of the foods found by a search.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FoodPage {
    pub foods: Vec<Food>,
    /// Foods Connect sent in the page, to ask for the next one, as some may be left out of `foods`
    pub count: u32,
    pub more: bool,
}

/// The foods to choose from without searching.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UsualFoods {
    pub recent: Vec<Food>,
    pub favorites: Vec<Food>,
}

/// A recipe of the user, in the list of them.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RecipeSummary {
    pub id: String,
    pub name: String,
    /// The recipe as a food to log, `None` when Connect doesn't tell what it has
    pub food: Option<Food>,
}

/// A recipe of the user, to see it or change it.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Recipe {
    /// `None` for a new one
    pub id: Option<String>,
    pub name: String,
    /// Servings it makes
    pub servings: f64,
    pub notes: Option<String>,
    pub ingredients: Vec<RecipeIngredient>,
}

/// A food in a recipe.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RecipeIngredient {
    pub food: Food,
    /// Id of the one of its servings it is measured in
    pub serving: String,
    /// Servings in the whole recipe
    pub quantity: f64,
}

/// A food logged in a meal.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LoggedFood {
    pub log_id: String,
    pub name: String,
    pub brand: Option<String>,
    /// Servings eaten
    pub quantity: f64,
    /// `None` for calories added without a food, which can only be deleted
    pub serving: Option<FoodServing>,
    /// Of all that was eaten
    pub nutrients: FoodNutrients,
}

/// A meal of a day, as set up in Connect.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FoodMeal {
    pub id: u64,
    /// `BREAKFAST`, `LUNCH`, `DINNER`, `SNACKS` or the name the user gave it
    pub name: String,
    pub nutrients: FoodNutrients,
    pub goals: FoodNutrients,
    pub foods: Vec<LoggedFood>,
}

/// The meals of a day and what to eat in all, adjusted to its activity.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FoodDay {
    pub goals: FoodNutrients,
    pub meals: Vec<FoodMeal>,
}
