// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

pub mod controllers;
mod settings;
#[cfg(feature = "testing")]
pub mod testing;
pub mod ui;

use jiff::civil::Date;
use mukwa_core::Money;
pub use mukwa_core::error::{Error, Result};
pub use settings::SettingsStore;
use uuid::Uuid;

use crate::ui::MainWindow;
use mukwa_core::migrator::Migrator;
use mukwa_core::service::{AccountType, Service};
use rusqlite::Connection;
use slint::{ComponentHandle, SharedString, ToSharedString};
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use tracing::debug;

pub fn init_service(dir: impl AsRef<Path>) -> anyhow::Result<Service> {
    let path = dir.as_ref().join("data.sqlite");
    debug!("Opening SQLite database at {:?}", &path);
    let mut connection = Connection::open(&path)?;
    let mut migrator = Migrator::new();
    migrator.load_embedded()?;
    migrator.migrate(&mut connection)?;

    connection.pragma_update(None, "journal_mode", "WAL")?;
    let service = Service::new(connection);
    service.check_credit_account_categories()?;
    Ok(service)
}

/// Run the application.
pub fn run() -> anyhow::Result<()> {
    let data_dir = if cfg!(debug_assertions) {
        PathBuf::from(".mukwa")
    } else {
        mukwa_core::data_dir()
    };

    let settings_dir = if cfg!(debug_assertions) {
        PathBuf::from(".mukwa")
    } else {
        mukwa_core::config_dir()
    };

    fs::create_dir_all(&data_dir)?;
    fs::create_dir_all(&settings_dir)?;
    let main_window = MainWindow::new()?;
    let service = init_service(data_dir)?;
    let settings = SettingsStore::open(settings_dir.join("settings.toml"))?;
    controllers::bind_all(&main_window, &service, &settings)?;

    #[cfg(windows)]
    {
        use slint::winit_030::{
            WinitWindowAccessor,
            winit::platform::windows::{CornerPreference, WindowExtWindows},
        };
        let main_window_weak = main_window.as_weak();

        slint::spawn_local(async move {
            let main_window = main_window_weak.unwrap();
            let handle = main_window.window().winit_window().await.unwrap();
            handle.set_corner_preference(CornerPreference::Round);
        })
        .unwrap();
    }

    #[cfg(target_os = "linux")]
    slint::set_xdg_app_id("com.wakunguma.Mukwa")?;

    main_window.run()?;
    Ok(())
}

pub trait TryFromSlintArg<T> {
    type Err;
    fn try_from_arg(self) -> std::result::Result<T, Self::Err>;
}

impl TryFromSlintArg<Money> for SharedString {
    type Err = Error;

    fn try_from_arg(self) -> std::result::Result<Money, Self::Err> {
        Money::from_str(&self)
    }
}

impl TryFromSlintArg<Uuid> for SharedString {
    type Err = uuid::Error;

    fn try_from_arg(self) -> std::result::Result<Uuid, Self::Err> {
        Uuid::from_str(&self)
    }
}

impl TryFromSlintArg<String> for SharedString {
    type Err = !;

    fn try_from_arg(self) -> std::result::Result<String, Self::Err> {
        Ok(self.to_string())
    }
}

impl<T> TryFromSlintArg<T> for T {
    type Err = !;

    fn try_from_arg(self) -> std::result::Result<T, Self::Err> {
        Ok(self)
    }
}

impl TryFromSlintArg<Date> for ui::Date {
    type Err = jiff::Error;

    fn try_from_arg(self) -> std::result::Result<Date, Self::Err> {
        Date::try_from(self)
    }
}

impl TryFromSlintArg<AccountType> for ui::AccountType {
    type Err = !;
    fn try_from_arg(self) -> std::result::Result<AccountType, Self::Err> {
        let account_type = match self {
            ui::AccountType::Cash => AccountType::Cash,
            ui::AccountType::Credit => AccountType::Credit,
        };
        Ok(account_type)
    }
}

pub trait ToSlintType<T> {
    fn to_slint_type(self) -> T;
}

impl ToSlintType<SharedString> for Money {
    fn to_slint_type(self) -> SharedString {
        self.to_shared_string()
    }
}

impl ToSlintType<SharedString> for String {
    fn to_slint_type(self) -> SharedString {
        self.to_shared_string()
    }
}

impl ToSlintType<SharedString> for Uuid {
    fn to_slint_type(self) -> SharedString {
        self.to_shared_string()
    }
}

impl ToSlintType<ui::Date> for Date {
    fn to_slint_type(self) -> ui::Date {
        self.into()
    }
}

impl<T> ToSlintType<T> for T {
    fn to_slint_type(self) -> T {
        self
    }
}
