// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use crate::ui::{self, CalendarState, MainWindow};
use jiff::civil::Date;
use jiff::{ToSpan, ZonedDateTime};
use mukwa_macros::{callback, controller};
use slint::{ModelRc, VecModel};
use std::rc::Rc;

pub fn bind(window: &ui::MainWindow) {
    CalendarController::bind(window);
}

#[derive(Clone)]
struct CalendarController;

#[controller(CalendarState<'a>)]
impl CalendarController {
    fn bind(window: &MainWindow) -> CalendarController {
        let controller = CalendarController;
        controller.register_callbacks(window);
        controller
    }

    #[callback]
    fn today(&self) -> Date {
        ZonedDateTime::now().date()
    }

    #[callback]
    fn increment_month(&self, date: Date) -> Date {
        date.saturating_add(1.month())
    }

    #[callback]
    fn increment_week(&self, date: Date) -> Date {
        date.saturating_add(1.week())
    }

    #[callback]
    fn increment_day(&self, date: Date) -> Date {
        date.saturating_add(1.day())
    }

    #[callback]
    fn decrement_month(&self, date: Date) -> Date {
        date.saturating_sub(1.month())
    }

    #[callback]
    fn decrement_week(&self, date: Date) -> Date {
        date.saturating_sub(1.week())
    }

    #[callback]
    fn decrement_day(&self, date: Date) -> Date {
        date.saturating_sub(1.day())
    }

    #[callback]
    fn days_in_month(&self, date: Date) -> ModelRc<ModelRc<i32>> {
        // Pad with 0 for the out of month days to align the calendar grid
        let offset = date.first_of_month().weekday().to_sunday_zero_offset();
        let mut days: Vec<i32> = vec![0; offset as usize];

        for d in 1..=date.days_in_month() {
            days.push(d as i32);
        }

        let weeks: Vec<_> = days
            .chunks(7)
            .map(|chunk| ModelRc::new(Rc::new(VecModel::from(chunk.to_vec()))))
            .collect();
        ModelRc::new(Rc::new(VecModel::from(weeks)))
    }
}

#[cfg(test)]
mod test {
    use slint::ComponentHandle;

    use super::*;
    use crate::ui::{CalendarState, MainWindow};

    #[test]
    fn increment_week() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let window = MainWindow::new().unwrap();
        bind(&window);
        let test_date = |date: ui::Date, expected: ui::Date| {
            let calendar_state = window.global::<CalendarState>();
            let date = calendar_state.invoke_increment_week(date);
            assert_eq!(date, expected);
        };
        test_date(
            ui::Date {
                day: 1,
                month: 1,
                year: 2020,
            },
            ui::Date {
                day: 8,
                month: 1,
                year: 2020,
            },
        );
        test_date(
            ui::Date {
                day: 25,
                month: 3,
                year: 2020,
            },
            ui::Date {
                day: 1,
                month: 4,
                year: 2020,
            },
        );
        Ok(())
    }
}
