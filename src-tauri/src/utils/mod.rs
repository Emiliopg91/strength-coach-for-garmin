#[cfg(target_os = "linux")]
pub mod appimage;
pub mod autostart;
pub mod constants;
pub mod events;
pub mod heart_rate;
pub mod http;
pub mod isolation;
pub mod notifications;
pub mod open;
mod pdf;
pub mod single_instance;
pub mod strength;
pub mod time;
pub mod translations;
pub mod ui;
pub mod weight;
