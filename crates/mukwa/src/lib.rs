// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

pub mod controllers;
mod settings;
#[cfg(feature = "testing")]
pub mod testing;
pub mod ui;

pub use mukwa_core::error::{Error, Result};
pub use settings::SettingsStore;

use crate::ui::MainWindow;
use mukwa_core::migrator::Migrator;
use mukwa_core::service::Service;
use rusqlite::Connection;
use slint::ComponentHandle;
use std::fs;
use std::fs::File;
use std::path::{Path, PathBuf};
use jiff::ZonedDateTime;
use tracing::debug;
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};
use mukwa_core::error::ErrorExt;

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

/// Creates a `.zip` file containing the database and settings files.
fn backup(service: &Service,settings: &SettingsStore,dir: impl AsRef<Path>) -> anyhow::Result<()> {
    let now = ZonedDateTime::now();
    let path = dir.as_ref().join(format!("mukwa-backup-{now}"));
    // TODO:
    // - test file already exists
    // - test dir already exists
    // - delete any old directories
    // - run migrations when importing?
    // - add backup metadata file
    // - only parse known settings TOML and ignore unknown fields, for future compatibility

    let file = File::create(&path)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Zstd);
    let dir = std::env::temp_dir().join(format!("mukwa-backup-{}",Uuid::now_v7()));
    fs::create_dir_all(&dir)?;
    service.vacuum(dir.join("data.sqlite"))?;

    for entry in fs::read_dir(&dir)?{
        let entry = entry.context("Error while zipping backup")?;
        let path = entry.path();

        if path.is_file(){
            dbg!(&path);
            // zip.start_file()
        } else {

        }
    }
    // TODO: delete dir
    anyhow::Ok(())
}

/// Overwrites everything
fn restore_from_backup(path: impl AsRef<Path>){

}

#[cfg(test)]
mod test {
    use tempfile::tempdir;
    use super::*;

    #[test]
    fn test_backup() -> anyhow::Result<()> {
        let temp_dir = tempdir()?;
        let service = Service::open_in_memory()?;
        let settings = SettingsStore::open_in_memory();
        // backup(&service,&settings,temp_dir.path())?;
        backup(&service,&settings,".")?;

        anyhow::Ok(())
    }
}