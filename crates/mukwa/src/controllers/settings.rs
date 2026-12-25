// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use std::rc::Rc;

use crate::settings::SettingsStore;
use crate::ui;
use mukwa_macros::{callback, controller};
use slint::{ComponentHandle, Global, ToSharedString};

pub fn bind(window: &ui::MainWindow, settings: SettingsStore) {
    SettingsController::bind(window, settings);
}

#[derive(Clone)]
pub struct SettingsController {
    store: SettingsStore,
    state: Rc<ui::Settings<'static>>,
}

#[controller(ui::Settings<'a>)]
impl SettingsController {
    fn bind(window: &ui::MainWindow, settings: SettingsStore) -> SettingsController {
        let settings_state = window.global::<ui::Settings>();
        let colors: ui::Colors = window.global();

        settings_state.set_currency_code(settings.currency_code().to_shared_string());
        settings_state.set_font_family(settings.font_family().to_shared_string());
        settings_state.set_color_scheme(settings.color_scheme().into());
        settings_state.set_date_format(settings.date_format().to_shared_string());
        colors.set_scheme(settings.color_scheme().into());

        let controller = SettingsController {
            state: Rc::new(settings_state.as_weak().unwrap()),
            store: settings.clone(),
        };
        controller.register_callbacks(window);

        controller
    }

    #[callback]
    fn set_color_scheme(&self, scheme: slint::language::ColorScheme) -> anyhow::Result<()> {
        self.store.set_color_scheme(scheme.into())?;
        self.state.set_color_scheme(scheme);
        anyhow::Ok(())
    }

    #[callback]
    fn set_font_family(&self, family: String) -> anyhow::Result<()> {
        self.store.set_font_family(&family)?;
        self.state.set_font_family(family.to_shared_string());
        anyhow::Ok(())
    }

    #[callback]
    fn set_currency_code(&self, code: String) -> anyhow::Result<()> {
        self.store.set_currency_code(&code)?;
        self.state.set_currency_code(code.to_shared_string());
        anyhow::Ok(())
    }

    #[callback]
    fn set_date_format(&self, format: String) -> anyhow::Result<()> {
        self.store.set_date_format(format.as_str().into())?;
        self.state.set_date_format(format.to_shared_string());
        anyhow::Ok(())
    }
}
