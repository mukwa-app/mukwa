// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use crate::ui::{self, MainWindow};
use anyhow::Context;
use jiff::ZonedDateTime;
use jiff::civil::Date;
use mukwa_core::Money;
use mukwa_core::fmt::CurrencyFormatter;
use mukwa_macros::{callback, controller};
use slint::ComponentHandle;
use std::{rc::Rc, str::FromStr};
use tracing::warn;

pub fn bind(main_window: &ui::MainWindow) -> anyhow::Result<()> {
    ApiController::bind(main_window)?;
    anyhow::Ok(())
}

#[derive(Clone)]
struct ApiController {
    window: Rc<ui::MainWindow>,
}

#[controller(ui::Api<'a>)]
impl ApiController {
    fn bind(window: &MainWindow) -> anyhow::Result<ApiController> {
        #[cfg(target_os = "linux")]
        if let Ok(desktop_env) = std::env::var("XDG_CURRENT_DESKTOP")
            && desktop_env == "GNOME"
        {
            use slint::Global;

            let api = ui::Api::get(window);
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

        let controller = ApiController {
            window: Rc::new(window.clone_strong()),
        };
        controller.register_callbacks(window);
        anyhow::Ok(controller)
    }

    #[callback]
    fn sub_money(&self, a: Money, b: Money) -> Money {
        a - b
    }

    #[callback]
    fn add_money(&self, a: Money, b: Money) -> Money {
        a + b
    }

    #[callback]
    fn format_money_without_symbol(&self, value: String) -> String {
        // Empty strings represent null values
        if value.is_empty() {
            return value;
        }

        let formatter = CurrencyFormatter::new();
        match Money::from_str(&value) {
            Ok(value) => formatter.format_money_without_symbol(value),
            Err(err) => {
                warn!("Error parsing Money: {err}");
                formatter.format_money_without_symbol(Money::ZERO)
            }
        }
    }

    #[callback]
    fn parse_date(&self, value: String) -> ui::Date {
        let date = Date::strptime("%Y-%m-%d", &value)
            .inspect_err(|err| warn!("{err}"))
            .unwrap_or(ZonedDateTime::now().date());

        ui::Date {
            year: date.year() as i32,
            month: date.month() as i32,
            day: date.day() as i32,
        }
    }

    #[callback]
    fn parse_money(&self, value: String) -> anyhow::Result<Money> {
        Money::from_str(&value).context("Failed to parse Money")
    }

    #[callback]
    fn today(&self) -> String {
        ZonedDateTime::now().date().to_string()
    }

    #[callback]
    fn money_to_float(&self, value: Money) -> f32 {
        value.inner() as f32
    }

    #[callback]
    fn money_to_int(&self, value: Money) -> i32 {
        // FIXME: this is lossy, and large amounts will be clipped, anything over ~2400
        value.inner() as i32
    }

    #[callback]
    fn int_to_money(&self, value: i32) -> Money {
        Money::from_scaled(value as i64)
    }

    #[callback]
    fn desktop_environment(&self) -> String {
        std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default()
    }

    #[callback]
    fn set_maximized(&self, maximized: bool) -> bool {
        self.window.window().set_maximized(maximized);
        self.window.window().is_maximized()
    }

    #[callback]
    fn minimize(&self) {
        self.window.window().set_minimized(true);
    }

    #[callback]
    fn window_size(&self) -> (f32, f32) {
        let window = self.window.window();
        let size = window.size().to_logical(window.scale_factor());
        (size.height, size.width)
    }

    #[callback]
    fn window_position(&self) -> (f32, f32) {
        let window = self.window.window();
        let pos = window.position().to_logical(window.scale_factor());
        (pos.x, pos.y)
    }
}

#[cfg(test)]
mod test {
    use anyhow::Ok;
    use slint::Global;
    use slint::LogicalSize;

    use super::*;
    use crate::ui::{Api, MainWindow};

    #[test]
    fn window_size_returns_correct_order() -> anyhow::Result<()> {
        // The height must be returned first because slint
        // orders them alphabetically

        i_slint_backend_testing::init_no_event_loop();
        let window = MainWindow::new()?;
        window.window().set_size(LogicalSize::new(250.0, 500.0));

        ApiController::bind(&window)?;
        let state = Api::get(&window);
        let (height, width) = state.invoke_window_size();
        assert_eq!(height, 500.0);
        assert_eq!(width, 250.0);
        Ok(())
    }
}
