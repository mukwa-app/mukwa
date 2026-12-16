// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use crate::ui;
use jiff::ZonedDateTime;
use jiff::civil::Date;
use mukwa_core::fmt::CurrencyFormatter;
use mukwa_core::{Money, error::ErrorExt};
use slint::{ComponentHandle, ToSharedString};
use std::str::FromStr;
use tracing::warn;

pub fn bind(main_window: &ui::MainWindow) -> anyhow::Result<()> {
    let api = main_window.global::<ui::Api>();

    #[cfg(target_os = "linux")]
    if let Ok(desktop_env) = std::env::var("XDG_CURRENT_DESKTOP")
        && desktop_env == "GNOME"
    {
        let output = std::process::Command::new("sh")
            .args([
                "-c",
                "gsettings get org.gnome.desktop.wm.preferences button-layout",
            ])
            .output()?;

        let button_layout = String::from_utf8(output.stdout)?;

        if button_layout.contains("minimize") {
            api.set_show_minimize_icon(true);
        }
        if button_layout.contains("maximize") {
            api.set_show_maximize_icon(true);
        }
    }

    api.on_sub_money(|a, b| {
        let a = Money::from_str(&a);
        let b = Money::from_str(&b);
        debug_assert!(a.is_ok());
        debug_assert!(b.is_ok());

        (a.unwrap_or_default() - b.unwrap_or_default()).to_shared_string()
    });

    api.on_desktop_environment(|| {
        std::env::var("XDG_CURRENT_DESKTOP")
            .unwrap_or_default()
            .to_shared_string()
    });

    api.on_add_money(|a, b| {
        let a = Money::from_str(&a);
        let b = Money::from_str(&b);
        debug_assert!(a.is_ok());
        debug_assert!(b.is_ok());

        (a.unwrap_or_default() + b.unwrap_or_default()).to_shared_string()
    });

    api.on_set_maximized({
        let window = main_window.clone_strong();
        move |maximized| {
            let window = window.window();
            window.set_maximized(maximized);
            window.is_maximized()
        }
    });

    api.on_minimize({
        let window = main_window.clone_strong();
        move || {
            let window = window.window();
            window.set_minimized(true);
        }
    });

    api.on_format_money_without_symbol({
        move |value| {
            // Empty strings represent null values
            if value.is_empty() {
                return value;
            }

            let formatter = CurrencyFormatter::new();
            match Money::from_str(&value) {
                Ok(value) => formatter
                    .format_money_without_symbol(value)
                    .to_shared_string(),
                Err(err) => {
                    warn!("Error parsing Money: {err}");
                    formatter
                        .format_money_without_symbol(Money::ZERO)
                        .to_shared_string()
                }
            }
        }
    });

    api.on_window_size({
        let window = main_window.as_weak();
        move || {
            if let Some(window) = window.upgrade() {
                let window = window.window();
                let size = window.size().to_logical(window.scale_factor());
                return (size.height, size.width);
            }
            warn!("Empty window");
            (0.0, 0.0)
        }
    });

    api.on_window_position({
        let window = main_window.as_weak();
        move || {
            if let Some(window) = window.upgrade() {
                let window = window.window();
                let pos = window.position().to_logical(window.scale_factor());
                return (pos.x, pos.y);
            }
            warn!("Empty window");
            (0.0, 0.0)
        }
    });

    api.on_parse_date(|date| {
        let date = Date::strptime("%Y-%m-%d", &date)
            .inspect_err(|err| warn!("{err}"))
            .unwrap_or(ZonedDateTime::now().date());

        ui::Date {
            year: date.year() as i32,
            month: date.month() as i32,
            day: date.day() as i32,
        }
    });

    api.on_parse_money(|value| {
        Money::from_str(&value)
            .context("Failed to parse Money")
            .inspect_err(|err| warn!("{}", err.report()))
            .unwrap_or_default()
            .to_shared_string()
    });

    api.on_today(|| ZonedDateTime::now().date().to_shared_string());
    api.on_money_to_float(|money| {
        Money::from_str(&money)
            .context("Failed to parse Money")
            .inspect_err(|err| warn!("{}", err.report()))
            .unwrap_or_default()
            .inner() as f32
    });
    api.on_money_to_int(|money| {
        Money::from_str(&money)
            .context("Failed to parse Money")
            .inspect_err(|err| warn!("{}", err.report()))
            .unwrap_or_default()
            .inner() as i32 // FIXME: this is lossy, and large amounts will be clipped, anything over ~2400
    });
    api.on_int_to_money(|value| Money::from_scaled(value.into()).to_shared_string());
    anyhow::Ok(())
}
