//! What the model knows about the app and the profile. It never gets paths or files: it reads
//! the data of the profile through the tools of the MCP server.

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
         nutrition. Give practical, evidence-based advice and be concise. {data}\n\n\
         Always answer in {language}. Give weights in {weight} and distances in {distance}. \
         Format the answer in Markdown: short paragraphs, lists, bold for the key figures and \
         small tables to compare numbers. Keep headings for long answers only, and no links.",
        app = *constants::APP_NAME,
        data = "Your tools read their data in the app: activities and their sets, exercises \
                with their history and records, progression suggestions, workouts and their \
                schedule, and body metrics. When an answer depends on their data, read it \
                instead of asking them for it, and base the advice on it.",
    )
}

/// Instructions that change between questions, after the cached ones.
pub(in crate::logic::assistant) fn context() -> String {
    format!("Today is {}.", Local::now().format("%A, %Y-%m-%d"))
}
