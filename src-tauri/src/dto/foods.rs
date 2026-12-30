//! Food of the database of Garmin Connect and food logged there. None of it is stored.

use rmcp::schemars;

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
    /// What to suggest logging of it, only known in the favorites and the recent foods: what was last logged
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

/// What the user marked as a favorite in Connect.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Favorites {
    pub foods: Vec<Food>,
    pub meals: Vec<CustomMealSummary>,
}

/// What the user has created in Connect as foods to log, each list `None` if it can't be known.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FoodLibrary {
    pub custom: Option<Vec<Food>>,
    pub meals: Option<Vec<CustomMealSummary>>,
    /// Without those Connect doesn't tell what they have
    pub recipes: Option<Vec<Food>>,
}

/// The foods to choose from without searching.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UsualFoods {
    pub recent: Vec<Food>,
    pub favorites: Favorites,
}

/// What a serving has besides its calories and macronutrients, each `None` when not known. Named as in Connect.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, Default, PartialEq, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct OtherNutrients {
    /// In grams
    pub fiber: Option<f64>,
    /// In grams
    pub sugar: Option<f64>,
    /// In grams
    pub added_sugars: Option<f64>,
    /// In grams
    pub saturated_fat: Option<f64>,
    /// In grams
    pub monounsaturated_fat: Option<f64>,
    /// In grams
    pub polyunsaturated_fat: Option<f64>,
    /// In grams
    pub trans_fat: Option<f64>,
    /// In milligrams
    pub cholesterol: Option<f64>,
    /// In milligrams: salt has 400 per gram
    pub sodium: Option<f64>,
    /// In milligrams
    pub potassium: Option<f64>,
    /// In milligrams
    pub calcium: Option<f64>,
    /// In milligrams
    pub iron: Option<f64>,
    /// In micrograms
    pub vitamin_a: Option<f64>,
    /// In milligrams
    pub vitamin_c: Option<f64>,
    /// In micrograms
    pub vitamin_d: Option<f64>,
}

impl OtherNutrients {
    /// Each one with the key of its name and its unit.
    pub fn values(&self) -> [(&'static str, &'static str, Option<f64>); 15] {
        [
            ("fiber", "g", self.fiber),
            ("sugar", "g", self.sugar),
            ("added_sugars", "g", self.added_sugars),
            ("saturated_fat", "g", self.saturated_fat),
            ("monounsaturated_fat", "g", self.monounsaturated_fat),
            ("polyunsaturated_fat", "g", self.polyunsaturated_fat),
            ("trans_fat", "g", self.trans_fat),
            ("cholesterol", "mg", self.cholesterol),
            ("sodium", "mg", self.sodium),
            ("potassium", "mg", self.potassium),
            ("calcium", "mg", self.calcium),
            ("iron", "mg", self.iron),
            ("vitamin_a", "µg", self.vitamin_a),
            ("vitamin_c", "mg", self.vitamin_c),
            ("vitamin_d", "µg", self.vitamin_d),
        ]
    }
}

/// A food created by the user in Connect.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CustomFood {
    /// Its first serving is the one that can be changed
    pub food: Food,
    /// Of its first serving
    pub other: OtherNutrients,
}

/// A food of the user to create or change.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CustomFoodValues {
    /// `None` for a new one
    pub id: Option<String>,
    pub name: String,
    pub brand: Option<String>,
    /// One of those Connect allows, such as `g`
    pub unit: String,
    /// Units in the serving, such as 100 with grams
    pub units: f64,
    /// Of the serving
    pub nutrients: FoodNutrients,
    pub other: OtherNutrients,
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

/// A meal of the user: some foods with a name, to log them at once. Not one of the meals of a day.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CustomMeal {
    /// `None` for a new one
    pub id: Option<u64>,
    pub name: String,
    pub foods: Vec<RecipeIngredient>,
}

/// A meal of the user, in the list of them.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CustomMealSummary {
    pub id: u64,
    pub name: String,
    /// `None` when any of them isn't understood
    pub foods: Option<Vec<RecipeIngredient>>,
}

/// A food in a recipe, or in a meal of the user.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RecipeIngredient {
    pub food: Food,
    /// Id of the one of its servings it is measured in
    pub serving: String,
    /// Servings in all of it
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
    /// The food itself, only with that serving, to add it to a meal of the user
    pub food: Option<Food>,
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
