// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use crate::ui;
use crate::ui::MainWindow;
use jiff::civil::Date;
use mukwa_core::fmt::{CurrencyFormatter, DateFormat};
use mukwa_core::{Currency, Money, fmt};
use mukwa_macros::{callback, controller};
use slint::{ComponentHandle, ModelRc, ToSharedString, VecModel};
use std::collections::HashSet;
use std::rc::Rc;
use std::str::FromStr;
use std::time::Instant;
use tracing::warn;

pub fn bind(window: &MainWindow) {
    GlobalController::bind(window);
}

#[derive(Clone)]
struct GlobalController;

#[controller(ui::State<'a>)]
impl GlobalController {
    fn bind(window: &MainWindow) -> GlobalController {
        let instant = Instant::now();
        let mut database = fontdb::Database::new();
        database.load_system_fonts();

        let mut families = HashSet::new();
        for face in database.faces() {
            for (family, _) in &face.families {
                families.insert(family);
            }
        }

        let mut families: Vec<_> = families.iter().collect();
        families.sort();

        let fonts: Vec<_> = families
            .iter()
            .map(|family| ui::ComboBoxItem {
                value: family.to_shared_string(),
                text: family.to_shared_string(),
                ..Default::default()
            })
            .collect();
        let elapsed = instant.elapsed().as_millis();
        tracing::trace!("Loaded system fonts in {elapsed}ms");

        let currencies: Vec<_> = Currency::ALL_CURRENCIES
            .iter()
            .map(|currency| ui::ComboBoxItem {
                value: currency.code().to_shared_string(),
                text: currency.name().to_shared_string(),
                ..Default::default()
            })
            .collect();

        let currencies_model = Rc::new(VecModel::from(currencies));
        let currencies_model_rc = ModelRc::new(currencies_model);
        let fonts_model = Rc::new(VecModel::from(fonts));
        let fonts_model_rc = ModelRc::new(fonts_model);

        let state = window.global::<ui::State>();
        state.set_currency_options(currencies_model_rc);
        state.set_font_options(fonts_model_rc);

        let controller = GlobalController;
        controller.register_callbacks(window);
        controller
    }

    #[callback]
    fn format_dateym(&self, date: Date) -> String {
        date.strftime("%b %Y").to_string()
    }

    #[callback]
    fn format_date(&self, date: String, format: String) -> anyhow::Result<String> {
        let date = Date::strptime("%Y-%m-%d", date)?;
        let formatted_date = fmt::format_date(date, DateFormat::from(format.as_str()))?;
        anyhow::Ok(formatted_date)
    }

    #[callback]
    fn format_money(&self, value: String, currency_code: String) -> String {
        if value.is_empty() {
            return value;
        }

        match Money::from_str(&value) {
            Ok(value) => {
                let mut formatter = CurrencyFormatter::new();
                let currency = Currency::from_str(&currency_code).unwrap();
                formatter.set_currency(currency);
                match formatter.format_money(value) {
                    Ok(result) => result.to_string(),
                    Err(err) => {
                        warn!("Error occurred while formatting Money: {err}");
                        Money::ZERO.to_string()
                    }
                }
            }
            Err(err) => {
                warn!("Error parsing Money: {err}");
                Money::ZERO.to_string()
            }
        }
    }
}
