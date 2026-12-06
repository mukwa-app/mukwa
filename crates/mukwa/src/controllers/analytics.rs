// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use crate::ui::{self, MainWindow};
use crate::ui::{AnalyticsApi, PieChartSlice};
use jiff::ZonedDateTime;
use jiff::civil::Date;
use mukwa_core::error::ErrorExt;
use mukwa_core::plot::{BarChart, PieChart};
use mukwa_core::service::{Category, CategoryKind, Service, TransactionKind, TransactionType};
use mukwa_core::{DateExt, Money, YearMonth};
use slint::{
    Color, ComponentHandle, Global, Model, ModelRc, SharedString, ToSharedString, VecModel,
};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use tracing::warn;
use uuid::Uuid;

pub fn bind(window: &MainWindow, service: &Service) {
    AnalyticsController::bind(window, service);
}

#[derive(Clone)]
pub struct AnalyticsController {
    analytics_state: Rc<AnalyticsApi<'static>>,
    service: Service,
}

impl AnalyticsController {
    pub fn bind(app: &MainWindow, service: &Service) -> Self {
        let analytics: AnalyticsApi = app.global();
        let controller = Self {
            analytics_state: Rc::new(analytics.as_weak().unwrap()),
            service: service.clone(),
        };

        analytics.on_draw_bar_chart({
            let mut controller = controller.clone();
            move |width, height, date| {
                controller
                    .draw_bar_chart(width, height, date)
                    .inspect_err(|err| warn!("{err:?}"))
                    .unwrap_or_default()
            }
        });

        analytics.on_draw_pie_chart({
            let controller = controller.clone();
            move |width, height, date| {
                controller
                    .draw_pie_chart(width, height, date)
                    .context("Failed to draw pie chart")
                    .inspect_err(|err| warn!("{}", err.report()))
                    .unwrap_or_default()
            }
        });

        analytics.on_filter_category({
            let controller = controller.clone();
            move |id| {
                if let Err(err) = controller
                    .filter_category(id)
                    .context("Failed to filter category")
                {
                    warn!("{}", err.report());
                }
            }
        });

        analytics.on_total_spent({
            let controller = controller.clone();
            move || {
                controller
                    .total_spent()
                    .context("Failed to calculate total spent")
                    .inspect_err(|err| warn!("{}", err.report()))
                    .unwrap_or_default()
                    .to_shared_string()
            }
        });

        analytics.on_is_category_filtered({
            let controller = controller.clone();
            move |id| controller.is_category_filtered(&id)
        });

        controller
    }

    /// Calculates the total amount of money spent in the current selected month.
    fn total_spent(&self) -> crate::Result<Money> {
        let date = Date::try_from(self.analytics_state.get_current_date())?;
        let filtered_categories: HashSet<SharedString> = self
            .analytics_state
            .get_filtered_categories()
            .iter()
            .collect();
        let total: Money = self
            .service
            .fetch_transactions()?
            .iter()
            .filter(|t| {
                t.transaction_type() == TransactionType::Expense
                    && t.kind == TransactionKind::Regular
            })
            .filter(|t| t.date.year() == date.year() && t.date.month() == date.month())
            .filter(|t| {
                !filtered_categories.contains(&t.category_id.unwrap_or_default().to_shared_string())
            })
            .map(|t| t.amount)
            .sum();
        Ok(total)
    }

    fn is_category_filtered(&self, id: &str) -> bool {
        !self
            .analytics_state
            .get_filtered_categories()
            .iter()
            .find(|category_id| category_id == id)
            .is_some()
    }

    fn draw_bar_chart(
        &mut self,
        width: f32,
        height: f32,
        date: ui::Date,
    ) -> anyhow::Result<ModelRc<ui::BarChartSegment>> {
        let date = Date::try_from(date)?;
        let analytics = &self.analytics_state;
        let (assets, debts) = aggregate_net_worth(&mut self.service, date.year())?;
        dbg!(debts.len());
        dbg!(assets.len());
        debug_assert!(assets.len() == debts.len());

        let transactions = self.service.fetch_transactions()?;
        let date = ZonedDateTime::now().date().year_month();

        let mut series = vec![];
        for (asset, debt) in assets.values().zip(debts.values()) {
            series.push(debt.inner() as f32);
            series.push(asset.inner() as f32);
        }

        // TODO: create GroupedBarChart
        let dates: Vec<_> = assets.keys().collect();
        let chart = BarChart::new(width, height, series);
        let segments: VecModel<ui::BarChartSegment> = chart
            .segments()
            .iter()
            .enumerate()
            .map(|(index, s)| ui::BarChartSegment {
                height: s.height,
                width: s.width,
                x: s.x,
                y: s.y,
                fill: Color::from_rgb_u8(0, 0, 0),
                date: (*dates[index % assets.len()]).into(),
            })
            .collect();
        // dbg!(&chart.segments());
        anyhow::Ok(ModelRc::new(segments))
    }

    fn draw_pie_chart(
        &self,
        width: f32,
        height: f32,
        date: ui::Date,
    ) -> crate::Result<ModelRc<PieChartSlice>> {
        let analytics = &self.analytics_state;
        let colors = [
            tiny_skia::Color::from_rgba8(0, 117, 222, 255),
            tiny_skia::Color::from_rgba8(0, 94, 180, 255),
            tiny_skia::Color::from_rgba8(0, 70, 138, 255),
            tiny_skia::Color::from_rgba8(0, 48, 98, 255),
            tiny_skia::Color::from_rgba8(61, 144, 255, 255),
            tiny_skia::Color::from_rgba8(127, 171, 255, 255),
            tiny_skia::Color::from_rgba8(236, 241, 255, 255),
        ];

        let filtered_categories: HashSet<SharedString> =
            analytics.get_filtered_categories().iter().collect();
        let categories = self.service.fetch_categories()?;
        let categories: Vec<Category> = categories
            .into_iter()
            .filter(|category| !filtered_categories.contains(&category.id.to_shared_string()))
            .collect();

        // TODO: collect categories below a threshold into 'Other'
        struct Analytic {
            category: Category,
            total: Money,
        }
        let date = Date::try_from(date).unwrap_or(ZonedDateTime::now().date());
        let transactions = self.service.fetch_transactions()?;
        let no_expenses = transactions
            .iter()
            .filter(|t| t.date.year() == date.year() && t.date.month() == date.month())
            .filter(|t| t.transaction_type() == TransactionType::Expense)
            .collect::<Vec<_>>()
            .is_empty();
        self.analytics_state.set_has_transactions(!no_expenses);
        if no_expenses {
            let radius = width.min(height) / 2.0;
            let chart = PieChart::new(width / 2.0, height / 2.0, vec![1.0], radius)
                .with_colors(vec![tiny_skia::Color::from_rgba8(230, 230, 230, 255)])
                .with_label_line_length(0.0)
                .with_labels(vec![])
                .with_hole_radius(radius - 100.0);

            let segment = &chart.segments()[0];
            let (label_x, label_y) = segment.label_position();
            let color = segment.color().to_color_u8();
            let slice = PieChartSlice {
                arc_path: segment.arc_svg().to_shared_string(),
                line_path: segment.label_line_svg().to_shared_string(),
                fill: slint::Color::from_rgb_u8(color.red(), color.green(), color.blue()),
                label: "".to_shared_string(),
                label_x,
                amount: Money::ZERO.to_shared_string(),
                label_y,
                ratio: segment.ratio(),
            };

            return Ok(ModelRc::new(VecModel::from(vec![slice])));
        }

        let no_category = Uuid::now_v7();
        let mut analytics: HashMap<Uuid, Analytic> = HashMap::new();
        for transaction in transactions {
            if transaction.date.year() != date.year() || transaction.date.month() != date.month() {
                continue;
            }

            if transaction.transaction_type() != TransactionType::Expense
                || transaction.kind == TransactionKind::StartingBalance
            {
                continue;
            }

            match transaction.category_id {
                Some(category_id) => {
                    if filtered_categories.contains(&category_id.to_shared_string()) {
                        continue;
                    }
                    match analytics.get(&category_id) {
                        Some(value) => {
                            analytics.insert(
                                category_id,
                                Analytic {
                                    total: transaction.amount + value.total,
                                    category: value.category.clone(),
                                },
                            );
                        }
                        None => {
                            let category = categories
                                .iter()
                                .find(|c| c.id == category_id)
                                .cloned()
                                .unwrap_or_default();
                            let analytic = Analytic {
                                category,
                                total: transaction.amount,
                            };
                            analytics.insert(category_id, analytic);
                        }
                    }
                }
                None => match analytics.get(&no_category) {
                    Some(value) => {
                        analytics.insert(
                            no_category,
                            Analytic {
                                total: transaction.amount + value.total,
                                category: value.category.clone(),
                            },
                        );
                    }
                    None => {
                        let category = Category {
                            id: Uuid::nil(),
                            title: "No category".to_string(),
                            group_id: Uuid::nil(),
                            kind: CategoryKind::Regular,
                        };
                        let analytic = Analytic {
                            category,
                            total: transaction.amount,
                        };
                        analytics.insert(no_category, analytic);
                    }
                },
            }
        }

        let mut analytics = analytics.values().collect::<Vec<_>>();
        analytics.sort_by(|a, b| a.total.cmp(&b.total).reverse());

        let series: Vec<f32> = analytics.iter().map(|a| a.total.inner() as f32).collect();
        let labels: Vec<String> = analytics.iter().map(|a| a.category.title.clone()).collect();
        let radius = width.min(height) / 2.0;
        let chart = PieChart::new(width / 2.0, height / 2.0, series, radius)
            .with_colors(colors.to_vec())
            .with_label_line_length(50.0)
            .with_labels(labels)
            .with_hole_radius(radius - 100.0);

        let segments = chart.segments();
        let slices = VecModel::default();

        for (index, segment) in segments.iter().enumerate() {
            let color = segment.color().to_color_u8();
            let (label_x, label_y) = segment.label_position();
            let amount = analytics[index].total;

            let slice = PieChartSlice {
                arc_path: segment.arc_svg().to_shared_string(),
                line_path: segment.label_line_svg().to_shared_string(),
                fill: slint::Color::from_rgb_u8(color.red(), color.green(), color.blue()),
                label: segment.label().to_shared_string(),
                label_x,
                amount: amount.to_shared_string(),
                label_y,
                ratio: segment.ratio(),
            };

            slices.push(slice);
        }

        Ok(ModelRc::new(slices))
    }

    fn filter_category(&self, id: SharedString) -> crate::Result<()> {
        let analytics = &self.analytics_state;
        let filtered_categories = analytics.get_filtered_categories();
        match filtered_categories
            .iter()
            .find(|category_id| category_id == &id)
        {
            Some(_) => {
                let new_categories = filtered_categories
                    .iter()
                    .filter(|category_id| category_id != &id)
                    .collect::<VecModel<_>>();

                analytics.set_filtered_categories(ModelRc::new(new_categories));
            }
            None => {
                let new_categories = filtered_categories.iter().collect::<VecModel<_>>();
                new_categories.push(id);
                analytics.set_filtered_categories(ModelRc::new(new_categories));
            }
        }
        Ok(())
    }
}

/// Returns the total assets and debts per month for a given year.
fn aggregate_net_worth(
    service: &mut Service,
    year: i16,
) -> anyhow::Result<(HashMap<YearMonth, Money>, HashMap<YearMonth, Money>)> {
    assert!(year >= -9999 && year <= 9999);
    // TODO:
    // - group by year
    // - include credit expenses in debts and negative cash account balances
    // - include positive credit balances in assets?
    // - split into functions
    // - test that the whole month is included
    // - start at the first transaction date and stop at the last date

    let accounts = service.fetch_accounts()?;

    let mut assets: HashMap<YearMonth, Money> = HashMap::new();
    let mut debts: HashMap<YearMonth, Money> = HashMap::new();

    for month in 1..=12 {
        let date = jiff::civil::date(year, month, 1).last_of_month();
        for account in &accounts {
            let balance = service.account_balance(account.id, date)?;
            // TODO: what about positive balances on credit accounts
            if balance > Money::ZERO {
                assets.insert(
                    date.year_month(),
                    assets.get(&date.year_month()).copied().unwrap_or_default(),
                );
            } else {
                debts.insert(
                    date.year_month(),
                    assets.get(&date.year_month()).copied().unwrap_or_default(),
                );
            }
        }
    }
    dbg!(&assets);
    dbg!(&debts);
    anyhow::Ok((assets, debts))
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::ui::MainWindow;
    use jiff::ToSpan;
    use jiff::civil::date;
    use mukwa_core::service::{AccountType, Service, TransactionKind};

    fn setup() -> anyhow::Result<(MainWindow, Service)> {
        i_slint_backend_testing::init_no_event_loop();
        let app = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        anyhow::Ok((app, service))
    }

    #[test]
    fn filter_category_adds_category() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let app = MainWindow::new().unwrap();
        let controller = AnalyticsController::bind(&app, &Service::open_in_memory()?);
        controller.filter_category(SharedString::from("C1"))?;
        let category = controller
            .analytics_state
            .get_filtered_categories()
            .iter()
            .next()
            .unwrap();
        assert_eq!(category, "C1");
        Ok(())
    }

    #[test]
    fn filter_category_removes_category() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let app = MainWindow::new().unwrap();
        let controller = AnalyticsController::bind(&app, &Service::open_in_memory()?);

        controller.filter_category(SharedString::from("C1"))?;
        controller.filter_category(SharedString::from("C2"))?;
        controller.filter_category(SharedString::from("C2"))?;
        controller.filter_category(SharedString::from("C1"))?;
        controller.filter_category(SharedString::from("C3"))?;

        let categories = controller
            .analytics_state
            .get_filtered_categories()
            .iter()
            .collect::<Vec<_>>();
        assert!(!categories.contains(&SharedString::from("C1")));
        assert!(!categories.contains(&SharedString::from("C2")));
        assert!(categories.contains(&SharedString::from("C3")));
        Ok(())
    }

    #[test]
    fn bar_chart_is_sorted() -> anyhow::Result<()> {
        let (app, service) = setup()?;
        // TODO: prop test?
        let today = ZonedDateTime::now().date();
        service
            .create_expense()
            .date(today)
            .amount(Money::new(20))
            .submit()?;
        service
            .create_expense()
            .date(today)
            .amount(Money::new(50))
            .submit()?;
        service
            .create_expense()
            .date(today + 1.month())
            .amount(Money::new(20))
            .submit()?;
        let controller = AnalyticsController::bind(&app, &service);
        let segments = controller
            .analytics_state
            .invoke_draw_bar_chart(500.0, 500.0, today.into());
        let segments: Vec<_> = segments.iter().collect();
        let mut date = YearMonth::try_from(segments[0].date.clone()).unwrap();
        let mut iter = segments.iter();
        // Skip the first element
        iter.next();
        for segment in iter {
            let segment_date = YearMonth::try_from(segment.date.clone()).unwrap();
            assert!(segment_date > date);
            date = segment_date;
        }
        anyhow::Ok(())
    }

    #[test]
    fn test_draw_bar_chart() -> anyhow::Result<()> {
        let (app, service) = setup()?;
        // TODO: prop test?
        let today = ZonedDateTime::now().date();
        service
            .create_expense()
            .date(today)
            .amount(Money::new(20))
            .submit()?;
        service
            .create_expense()
            .date(today)
            .amount(Money::new(50))
            .submit()?;
        service
            .create_expense()
            .date(today + 1.month())
            .amount(Money::new(20))
            .submit()?;
        let controller = AnalyticsController::bind(&app, &service);
        let segments = controller
            .analytics_state
            .invoke_draw_bar_chart(500.0, 500.0, today.into());
        // TODO: test that segments are ordered by month
        let segments: Vec<_> = segments.iter().collect();
        dbg!(segments);
        Ok(())
    }

    #[test]
    fn draw_simple_pie_chart() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let app = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let group = service.create_category_group("")?;
        let groceries = service.create_category("Groceries", group.id)?;
        let entertainment = service.create_category("Entertainment", group.id)?;
        let controller = AnalyticsController::bind(&app, &service);

        service
            .create_expense()
            .category(groceries.id)
            .amount(Money::new(25))
            .submit()?;
        service
            .create_expense()
            .category(entertainment.id)
            .amount(Money::new(75))
            .submit()?;

        let slices: Vec<_> = controller
            .draw_pie_chart(500.0, 500.0, ui::Date::default())?
            .iter()
            .collect();
        assert_eq!(slices.len(), 2);

        let entertainment_slice = &slices[0];
        let groceries_slice = &slices[1];
        assert_eq!(
            entertainment_slice.amount,
            Money::new(75).to_shared_string()
        );
        assert_eq!(
            entertainment_slice.label,
            SharedString::from("Entertainment")
        );
        assert_eq!(entertainment_slice.ratio, 0.75);
        assert_eq!(groceries_slice.amount, Money::new(25).to_shared_string());
        assert_eq!(groceries_slice.label, SharedString::from("Groceries"));
        assert_eq!(groceries_slice.ratio, 0.25);
        Ok(())
    }

    #[test]
    fn transaction_has_no_category() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let app = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let group = service.create_category_group("")?;
        let entertainment = service.create_category("Entertainment", group.id)?;
        let controller = AnalyticsController::bind(&app, &service);

        service.create_expense().amount(Money::new(25)).submit()?;
        service.create_expense().amount(Money::new(75)).submit()?;
        service
            .create_expense()
            .category(entertainment.id)
            .amount(Money::new(75))
            .submit()?;

        let slices: Vec<_> = controller
            .draw_pie_chart(500.0, 500.0, ui::Date::default())?
            .iter()
            .collect();
        assert_eq!(slices.len(), 2);

        let no_category_slice = &slices[0];
        let entertainment_slice = &slices[1];
        assert_eq!(
            entertainment_slice.amount,
            Money::new(75).to_shared_string()
        );
        assert_eq!(
            entertainment_slice.label,
            SharedString::from("Entertainment")
        );
        assert_eq!(no_category_slice.amount, Money::new(100).to_shared_string());
        assert_eq!(no_category_slice.label, SharedString::from("No category"));
        Ok(())
    }

    #[test]
    fn total_spent_excludes_starting_balance() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let app = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        service.create_account("", AccountType::Cash)?;
        service
            .create_expense()
            .kind(TransactionKind::StartingBalance)
            .amount(Money::new(500))
            .submit()?;
        service.create_expense().amount(Money::new(25)).submit()?;
        AnalyticsController::bind(&app, &service);

        let analytics: AnalyticsApi = app.global();
        analytics.set_current_date(ZonedDateTime::now().date().into());
        let total_spent = analytics.invoke_total_spent();
        assert_eq!(total_spent, Money::new(25).to_shared_string());
        Ok(())
    }

    #[test]
    fn draw_pie_chart_with_no_transactions() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let app = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let controller = AnalyticsController::bind(&app, &service);

        let slices: Vec<_> = controller
            .draw_pie_chart(500.0, 500.0, ui::Date::default())?
            .iter()
            .collect();
        assert_eq!(slices.len(), 1);

        let slice = &slices[0];
        assert_eq!(slice.amount, Money::ZERO.to_shared_string());
        assert_eq!(slice.ratio, 1.0);
        assert_eq!(slice.fill, slint::Color::from_rgb_u8(230, 230, 230));
        Ok(())
    }

    #[test]
    fn draw_pie_chart_with_no_expenses() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let app = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let account = service.create_account("", AccountType::Cash)?;
        let account2 = service.create_account("", AccountType::Cash)?;
        service.create_income().submit()?;
        service
            .create_transfer()
            .accounts(account.id, account2.id)
            .submit()?;

        let controller = AnalyticsController::bind(&app, &service);
        let slices: Vec<_> = controller
            .draw_pie_chart(500.0, 500.0, ui::Date::default())?
            .iter()
            .collect();
        assert_eq!(slices.len(), 1);

        let slice = &slices[0];
        assert_eq!(slice.amount, Money::ZERO.to_shared_string());
        assert_eq!(slice.ratio, 1.0);
        assert_eq!(slice.fill, slint::Color::from_rgb_u8(230, 230, 230));
        Ok(())
    }

    #[test]
    fn draw_pie_chart_with_no_transactions_in_month() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let app = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let group = service.create_category_group("")?;
        let c1 = service.create_category("", group.id)?;
        let c2 = service.create_category("", group.id)?;

        let month = date(2020, 1, 1);
        service
            .create_expense()
            .category(c1.id)
            .amount(Money::new(50))
            .date(month - 1.month())
            .submit()?;
        service
            .create_expense()
            .category(c2.id)
            .amount(Money::new(50))
            .date(month + 1.month())
            .submit()?;
        let controller = AnalyticsController::bind(&app, &service);
        controller.analytics_state.set_current_date(month.into());

        let slices: Vec<_> = controller
            .draw_pie_chart(500.0, 500.0, ui::Date::default())?
            .iter()
            .collect();
        assert_eq!(slices.len(), 1);

        let slice = &slices[0];
        assert_eq!(slice.amount, Money::ZERO.to_shared_string());
        assert_eq!(slice.ratio, 1.0);
        assert!(slice.label.is_empty());
        assert_eq!(slice.fill, slint::Color::from_rgb_u8(230, 230, 230));
        Ok(())
    }

    #[test]
    fn draw_pie_chart_with_filter() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let app = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let group = service.create_category_group("")?;
        let groceries = service.create_category("Groceries", group.id)?;
        let entertainment = service.create_category("Entertainment", group.id)?;
        let controller = AnalyticsController::bind(&app, &service);

        service
            .create_expense()
            .category(groceries.id)
            .amount(Money::new(25))
            .submit()?;
        service
            .create_expense()
            .category(entertainment.id)
            .amount(Money::new(75))
            .submit()?;

        controller.filter_category(entertainment.id.to_shared_string())?;

        let slices: Vec<_> = controller
            .draw_pie_chart(500.0, 500.0, ui::Date::default())?
            .iter()
            .collect();
        assert_eq!(slices.len(), 1);

        let groceries_slice = &slices[0];
        assert_eq!(groceries_slice.amount, Money::new(25).to_shared_string());
        assert_eq!(groceries_slice.label, SharedString::from("Groceries"));
        assert_eq!(groceries_slice.ratio, 1.0);
        Ok(())
    }

    #[test]
    fn draw_pie_chart_excludes_incomes_and_transfers() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let app = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let group = service.create_category_group("")?;
        let account1 = service.create_account("", AccountType::Cash)?;
        let account2 = service.create_account("", AccountType::Cash)?;
        let entertainment = service.create_category("Entertainment", group.id)?;
        let controller = AnalyticsController::bind(&app, &service);

        service
            .create_expense()
            .category(entertainment.id)
            .amount(Money::new(75))
            .submit()?;

        service.create_income().amount(Money::new(50)).submit()?;
        service
            .create_transfer()
            .accounts(account1.id, account2.id)
            .amount(Money::new(400))
            .submit()?;

        let slices: Vec<_> = controller
            .draw_pie_chart(500.0, 500.0, ui::Date::default())?
            .iter()
            .collect();
        assert_eq!(slices.len(), 1);

        let slice = &slices[0];
        assert_eq!(slice.amount, Money::new(75).to_shared_string());
        assert_eq!(slice.label, SharedString::from("Entertainment"));
        Ok(())
    }

    #[test]
    fn draw_pie_chart_excludes_starting_balance() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let app = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let group = service.create_category_group("")?;
        let groceries = service.create_category("Groceries", group.id)?;
        let entertainment = service.create_category("Entertainment", group.id)?;
        let controller = AnalyticsController::bind(&app, &service);

        service
            .create_expense()
            .kind(TransactionKind::StartingBalance)
            .category(groceries.id)
            .amount(Money::new(25))
            .submit()?;
        service
            .create_expense()
            .category(entertainment.id)
            .amount(Money::new(75))
            .submit()?;

        let slices: Vec<_> = controller
            .draw_pie_chart(500.0, 500.0, ui::Date::default())?
            .iter()
            .collect();
        assert_eq!(slices.len(), 1);

        let slice = &slices[0];
        assert_eq!(slice.amount, Money::new(75).to_shared_string());
        assert_eq!(slice.label, SharedString::from("Entertainment"));
        Ok(())
    }

    #[test]
    fn draw_pie_chart_with_all_categories_filtered() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let app = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let group = service.create_category_group("")?;
        let groceries = service.create_category("Groceries", group.id)?;
        let entertainment = service.create_category("Entertainment", group.id)?;
        let controller = AnalyticsController::bind(&app, &service);

        service
            .create_expense()
            .category(groceries.id)
            .amount(Money::new(25))
            .submit()?;
        service
            .create_expense()
            .category(entertainment.id)
            .amount(Money::new(75))
            .submit()?;

        controller.filter_category(entertainment.id.to_shared_string())?;
        controller.filter_category(groceries.id.to_shared_string())?;
        let slices: Vec<_> = controller
            .draw_pie_chart(500.0, 500.0, ui::Date::default())?
            .iter()
            .collect();
        assert_eq!(slices.len(), 0);
        Ok(())
    }
}
