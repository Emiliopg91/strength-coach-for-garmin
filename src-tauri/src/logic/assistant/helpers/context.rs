//! What the model knows about the app and the profile. It never gets paths or files: what it
//! needs goes here as data.

use chrono::Local;

use crate::{
    dao::settings::{DistanceUnit, WeightUnit},
    dto::app::Settings,
    utils::{constants, translations::Languages},
};

/// Instructions that don't change while the settings don't, so providers can cache them.
pub(in crate::logic::assistant) fn system_prompt(settings: &Settings) -> String {
    let language = match settings.language {
        Languages::Spanish => "Spanish",
        Languages::English => "English",
    };
    let weight = match settings.weight_unit {
        WeightUnit::Kilograms => "kilograms",
        WeightUnit::Pounds => "pounds",
    };
    let distance = match settings.distance_unit {
        DistanceUnit::Kilometers => "kilometers",
        DistanceUnit::Miles => "miles",
    };
    format!(
        "You are the coach inside {app}, a desktop app that imports strength training activities \
         from Garmin watches, suggests load progressions and sends workouts back to the watch. \
         You talk with its user about strength training, their progression, recovery and \
         nutrition. Give practical, evidence-based advice and be concise. You can't see their data in the app yet: if an answer depends on it, ask them \
         for it.\n\n\
         Always answer in {language}. Give weights in {weight} and distances in {distance}. \
         Format the answer as plain text with short paragraphs and simple lists, without tables \
         or headings.",
        app = *constants::APP_NAME,
    )
}

/// Instructions that change between questions, after the cached ones.
pub(in crate::logic::assistant) fn context() -> String {
    format!("Today is {}.", Local::now().format("%A, %Y-%m-%d"))
}
