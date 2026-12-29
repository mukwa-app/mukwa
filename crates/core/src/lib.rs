// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

pub mod auto_update;
pub mod error;
pub mod fmt;
pub mod migrator;
mod money;
pub mod plot;
pub mod service;
pub mod store;

pub use error::{Error, Result};
use jiff::civil::Date;
pub use money::{Currency, Money};
use rusqlite::Connection;
use std::path::PathBuf;

use crate::migrator::Migrator;

pub trait DateExt {
    fn year_month(self) -> YearMonth;
}

/// `YearMonth` represents the year and month of a calendar date, without a day
/// or time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct YearMonth {
    year: i16,
    month: i8,
}

impl YearMonth {
    pub fn new(year: i16, month: i8) -> std::result::Result<YearMonth, jiff::Error> {
        let date = Date::new(year, month, 1)?;
        Ok(YearMonth {
            year: date.year(),
            month: date.month(),
        })
    }

    pub const fn constant(year: i16, month: i8) -> YearMonth {
        Date::constant(year, month, 1); // Make sure date is valid
        YearMonth { year, month }
    }

    pub const fn year(self) -> i16 {
        self.year
    }

    pub const fn month(self) -> i8 {
        self.month
    }
}

impl DateExt for Date {
    fn year_month(self) -> YearMonth {
        YearMonth {
            year: self.year(),
            month: self.month(),
        }
    }
}

impl std::fmt::Display for YearMonth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}-{}", self.year, self.month)
    }
}

impl From<Date> for YearMonth {
    fn from(value: Date) -> Self {
        value.year_month()
    }
}

impl From<YearMonth> for Date {
    fn from(value: YearMonth) -> Self {
        Date::constant(value.year(), value.month(), 1)
    }
}

impl core::ops::Add<jiff::Span> for YearMonth {
    type Output = YearMonth;

    fn add(self, rhs: jiff::Span) -> Self::Output {
        (Date::from(self) + rhs).into()
    }
}

impl core::ops::Sub<jiff::Span> for YearMonth {
    type Output = YearMonth;

    fn sub(self, rhs: jiff::Span) -> Self::Output {
        (Date::from(self) - rhs).into()
    }
}

/// Opens an in memory sqlite database for testing.
pub fn create_test_db() -> Connection {
    let mut connection = Connection::open_in_memory().expect("Failed to open sqlite connection");
    let mut migrator = Migrator::new();
    migrator.load_embedded().unwrap();
    migrator.migrate(&mut connection).unwrap();
    connection
}

/// Returns the path to the application's data directory.
///
/// # Panics
/// Panics if the system data directory cannot be found.
pub fn data_dir() -> PathBuf {
    dirs::data_dir().unwrap().join("Mukwa")
}

/// Returns the path to the application's config directory.
///
/// # Panics
/// Panics if the system's config directory cannot be found.
pub fn config_dir() -> PathBuf {
    dirs::config_dir().unwrap().join("Mukwa")
}

/// Returns the path to the application's log directory.
///
/// ## Platform specific
///
/// |Platform | Value                                |
/// | ------- | ------------------------------------ |
/// | Linux   | `$XDG_STATE_HOME`/Mukwa/logs         |
/// | macOS   | `$HOME`/Library/Logs/Mukwa           |
/// | Windows | `{LocalAppData}`/Mukwa/logs |
///
/// ## Panics
/// Panics if the system directories cannot be found.
pub fn log_dir() -> PathBuf {
    if cfg!(windows) {
        dirs::data_local_dir().unwrap().join("Mukwa/logs")
    } else if cfg!(target_os = "macos") {
        dirs::home_dir().unwrap().join("Library/Logs/Mukwa")
    } else {
        dirs::state_dir().unwrap().join("Mukwa/logs")
    }
}

pub fn map_value(mut value: f32, input_range: [f32; 2], output_range: [f32; 2]) -> f32 {
    if value > input_range[1] {
        value = input_range[1]
    } else if value < input_range[0] {
        value = input_range[0]
    }

    let input_span = input_range[1] - input_range[0];
    if input_span == 0.0 {
        return output_range[0];
    }

    let scale = (output_range[1] - output_range[0]) / input_span;
    output_range[0] + (value - input_range[0]) * scale
}
