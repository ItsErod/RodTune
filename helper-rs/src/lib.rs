//! Portable FPSTune logic. Windows scanning, fixes, and the desktop UI live behind cfg(windows).

pub mod analyzer;
pub mod bench;
pub mod bios;
pub mod brand;
pub mod catalog;
pub mod commands;
pub mod crash;
pub mod discord;
pub mod guide_steps;
pub mod history_log;
pub mod memory;
pub mod models;
pub mod names;
pub mod policy;
pub mod profiles;
pub mod rules;
pub mod score;
pub mod search_plan;
pub mod security;
pub mod session;
pub mod settings;
pub mod update;

#[cfg(windows)]
pub mod ui;
#[cfg(windows)]
pub mod win;

pub const VERSION: &str = "3.2.2";
pub const PRODUCTION_ORIGIN: &str = brand::SITE_ORIGIN;
pub const LEGACY_ORIGIN: &str = "https://rodtune.erod.dev";
pub const DEFAULT_PORT: u16 = 47821;
