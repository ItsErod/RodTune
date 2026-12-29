//! Portable FPSTune helper logic. Windows scanning and fixes live behind cfg(windows).

pub mod analyzer;
pub mod bios;
pub mod brand;
pub mod catalog;
pub mod commands;
pub mod crash;
pub mod discord;
pub mod memory;
pub mod models;
pub mod names;
pub mod rules;
pub mod score;
pub mod search_plan;
pub mod security;
pub mod update;

#[cfg(windows)]
pub mod win;

pub const VERSION: &str = "2.0.0";
pub const PRODUCTION_ORIGIN: &str = brand::SITE_ORIGIN;
pub const LEGACY_ORIGIN: &str = "https://rodtune.erod.dev";
pub const DEFAULT_PORT: u16 = 47821;
