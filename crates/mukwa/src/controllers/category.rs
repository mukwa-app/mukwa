// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use crate::ui::{self, ComboBoxItem};
use crate::ui::{CategoryState, MainWindow};
use jiff::ZonedDateTime;
use jiff::civil::Date;
use mukwa_core::error::ErrorExt;
use mukwa_core::service::{CreateBudgetOpts, Service};
use mukwa_core::{DateExt, Money};
use mukwa_macros::{callback, controller};
use slint::{
    ComponentHandle, DataTransfer, Global, Model, ModelExt, ModelRc, SharedString, ToSharedString,
    VecModel,
};
use std::rc::Rc;
use uuid::Uuid;

/// Binds the Slint callbacks to Rust methods.
pub fn bind(window: &MainWindow, service: &Service) -> crate::Result<()> {
    CategoryController::bind(window, service)?;
    Ok(())
}

#[derive(Clone)]
pub struct CategoryController {
    state: Rc<CategoryState<'static>>,
    service: Service,
}

#[controller(CategoryState<'a>)]
impl CategoryController {
    pub fn bind(window: &MainWindow, service: &Service) -> crate::Result<Self> {
        let category_state: CategoryState = window.global();
        let controller = CategoryController {
            service: service.clone(),
            state: Rc::new(category_state.as_weak().unwrap()),
        };

        controller.load_state()?;
        controller.register_callbacks(window);
        Ok(controller)
    }

    #[callback]
    fn load_state(&self) -> crate::Result<()> {
        let mut categories = self.service.fetch_categories()?;
        let mut category_groups = self.service.fetch_category_groups()?;
        categories.sort_by_key(|a| a.id);
        category_groups.sort_by_key(|a| a.id);

        let _category_options: Vec<ui::ComboBoxItem> = categories
            .iter()
            .map(|c| ui::ComboBoxItem {
                text: c.title.to_shared_string(),
                value: c.id.to_shared_string(),
                ..Default::default()
            })
            .collect();
        let categories: Vec<ui::Category> = categories.iter().map(|c| c.into()).collect();
        let category_groups: Vec<ui::CategoryGroup> =
            category_groups.iter().map(|c| c.into()).collect();

        let budgets: Vec<ui::Budget> = self
            .service
            .fetch_budgets_by_month(ZonedDateTime::now().date())?
            .iter()
            .map(|b| b.into())
            .collect();

        self.state
            .set_categories(ModelRc::new(VecModel::from(categories)));
        self.state
            .set_category_groups(ModelRc::new(VecModel::from(category_groups)));
        self.state
            .set_budgets(ModelRc::new(VecModel::from(budgets)));
        self.state
            .set_current_month(ZonedDateTime::now().date().into());
        Ok(())
    }

    fn load_categories(&self) -> crate::Result<()> {
        let categories: Vec<ui::Category> = self
            .service
            .fetch_categories()?
            .iter()
            .map(|c| c.into())
            .collect();
        self.state
            .set_categories(ModelRc::new(Rc::new(VecModel::from(categories))));
        Ok(())
    }

    #[callback]
    fn get_category_options(
        &self,
        categories: ModelRc<ui::Category>,
    ) -> crate::Result<ModelRc<ComboBoxItem>> {
        // TODO: might be bad for performance
        // TODO: skip account categories
        let mut items = vec![];
        for category in categories.iter() {
            let id = Uuid::parse_str(&category.id)?;
            let available = self
                .service
                .available_to_spend(id, ZonedDateTime::now().date())?;
            let item = ComboBoxItem {
                value: category.id.clone(),
                text: category.title.clone(),
                helper_text: available.to_shared_string(),
            };
            items.push(item);
        }

        Ok(ModelRc::new(VecModel::from(items)))
    }

    fn load_category_groups(&self) -> crate::Result<()> {
        let groups: Vec<ui::CategoryGroup> = self
            .service
            .fetch_category_groups()?
            .iter()
            .map(|c| c.into())
            .collect();
        self.state
            .set_category_groups(ModelRc::new(Rc::new(VecModel::from(groups))));
        Ok(())
    }

    fn load_budgets(&self) -> crate::Result<()> {
        let month = Date::try_from(self.state.get_current_month())?;
        let budgets: Vec<ui::Budget> = self
            .service
            .fetch_or_init_budgets(month)?
            .iter()
            .map(|b| b.into())
            .collect();
        self.state
            .set_budgets(ModelRc::new(Rc::new(VecModel::from(budgets))));
        Ok(())
    }

    #[callback]
    fn transfer_to_category(&self, data: DataTransfer) -> anyhow::Result<SharedString> {
        let id = data.plain_text()?;
        anyhow::Ok(id)
    }

    #[callback]
    fn category_to_transfer(&self, id: Uuid) -> DataTransfer {
        DataTransfer::from(id.to_shared_string())
    }

    #[callback]
    fn categories_in_group(&self, id: Uuid) -> ModelRc<ui::Category> {
        let filtered_categories = self
            .state
            .get_categories()
            .filter(move |category| category.group_id == id.to_shared_string());

        ModelRc::new(filtered_categories)
    }

    #[callback]
    fn set_budget_target(&mut self, category_id: Uuid, amount: Money) -> crate::Result<()> {
        self.service.set_budget_target(category_id, amount)?;
        Ok(())
    }

    #[callback]
    fn delete_budget_target(&mut self, category_id: String) -> crate::Result<()> {
        let category_id = Uuid::parse_str(&category_id)?;
        self.service.delete_budget_target(category_id)?;
        Ok(())
    }

    #[callback]
    fn get_budget(&self, category_id: Uuid, date: Date) -> ui::Budget {
        self.state
            .get_budgets()
            .iter()
            .find(|budget| {
                budget.category_id == category_id.to_shared_string()
                    && budget.month == date.month() as i32
                    && budget.year == date.year() as i32
            })
            .unwrap_or_default()
    }

    #[callback]
    fn get_category(&self, id: Uuid) -> ui::Category {
        self.state
            .get_categories()
            .iter()
            .find(|c| c.id == id.to_shared_string())
            .unwrap_or_default()
    }

    #[callback]
    fn set_current_budget_month(&self, date: Date) -> anyhow::Result<()> {
        self.state.set_current_month(date.into());
        self.load_budgets()?;
        anyhow::Ok(())
    }

    #[callback]
    fn left_to_assign(&self, date: Date) -> crate::Result<Money> {
        self.service
            .left_to_assign(date)
            .context("Error calculating left to assign")
    }

    #[callback]
    fn move_budget_money(
        &mut self,
        from: Uuid,
        to: Uuid,
        amount: Money,
        date: Date,
    ) -> anyhow::Result<()> {
        // TODO: assign in the current month
        // TODO: add to simulacrum
        // TODO: what about previous and forward dates
        debug_assert!(from != to);
        let budgets = self.service.fetch_budgets()?;
        let assigned = budgets
            .iter()
            .find(|b| {
                b.year == date.year() as i64
                    && b.month == date.month() as i64
                    && b.category_id == from
            })
            .map(|b| b.amount)
            .unwrap_or_default();
        let diff = (assigned - amount).max(Money::ZERO);
        self.service
            .assign_money(to, amount.min(assigned), date.year_month())?;
        self.service.assign_money(from, diff, date.year_month())?;
        self.load_state()?;
        anyhow::Ok(())
    }

    #[callback]
    fn get_budget_target(&self, category_id: Uuid) -> anyhow::Result<Money> {
        let amount = self
            .service
            .get_budget_target(category_id)?
            .unwrap_or_default();
        anyhow::Ok(amount)
    }

    #[callback]
    fn has_budget_target(&self, category_id: Uuid) -> crate::Result<bool> {
        Ok(self.service.get_budget_target(category_id)?.is_some())
    }

    #[callback]
    fn delete_category(&self, id: Uuid) -> anyhow::Result<()> {
        self.service.delete_category(id)?;
        self.load_categories()?;
        self.load_budgets()?;
        anyhow::Ok(())
    }

    #[callback]
    fn delete_category_group(&self, id: Uuid) -> anyhow::Result<()> {
        self.service.delete_category_group(id)?;
        self.load_budgets()?;
        self.load_category_groups()?;
        self.load_categories()?;
        anyhow::Ok(())
    }

    #[callback]
    fn left_to_spend_in_group(&self, id: Uuid, date: Date) -> crate::Result<Money> {
        let available = self.service.available_to_spend_in_group(id, date)?;
        Ok(available)
    }

    #[callback]
    fn total_spent_in_group(&self, id: Uuid, date: Date) -> crate::Result<Money> {
        let total = self.service.total_spent_in_group(id, date)?;
        Ok(total)
    }

    #[callback]
    fn total_spent(&self, id: Uuid) -> crate::Result<Money> {
        let budget = self.service.get_budget(id)?;
        let date = Date::new(budget.year as i16, budget.month as i8, 1)?;
        let total = self.service.total_spent(budget.category_id, date)?;
        Ok(total)
    }

    #[callback]
    fn left_to_spend(&self, id: Uuid, date: Date) -> crate::Result<Money> {
        let available = self.service.available_to_spend(id, date)?;
        Ok(available)
    }

    #[callback]
    fn total_assigned_in_group(&self, id: Uuid, date: Date) -> crate::Result<Money> {
        let total = self.service.total_assigned_in_group(id, date)?;
        Ok(total)
    }

    #[callback]
    fn total_assigned(&self, id: Uuid, date: Date) -> crate::Result<Money> {
        let total = self.service.total_assigned(id, date)?;
        Ok(total)
    }

    #[callback]
    fn total_spent_in_category(&self, id: Uuid, date: Date) -> crate::Result<Money> {
        let total = self.service.total_spent_in_category(id, date)?;
        Ok(total)
    }

    #[callback]
    fn assign_money(&mut self, id: Uuid, amount: Money, date: Date) -> crate::Result<()> {
        self.service.assign_money(id, amount, date.year_month())?;
        self.load_budgets()?;
        self.load_categories()?;
        self.load_category_groups()?;
        Ok(())
    }

    #[callback]
    fn move_category(&self, id: Uuid, group_id: Uuid) -> crate::Result<()> {
        self.service.move_category(id, group_id)?;
        self.load_categories()?;
        self.load_category_groups()?;
        self.load_budgets()?;
        Ok(())
    }

    #[callback]
    fn create_category(&self, title: String, group_id: Uuid) -> anyhow::Result<()> {
        let category = self.service.create_category(&title, group_id)?;
        let date = Date::try_from(self.state.get_current_month())?;
        self.service.create_budget(CreateBudgetOpts {
            amount: Some(Money::ZERO),
            month: Some(date),
            category_id: category.id,
        })?;
        self.state
            .get_categories()
            .push_row(category.into())
            .map_err(|err| mukwa_core::Error::with_source(&err.to_string(), err))?;
        self.load_budgets()?;
        anyhow::Ok(())
    }

    #[callback]
    fn update_category(&self, id: Uuid, title: String) -> anyhow::Result<()> {
        self.service.update_category(id, &title)?;
        self.load_categories()?;
        self.load_budgets()?;
        anyhow::Ok(())
    }

    #[callback]
    fn update_category_group(&self, id: Uuid, title: String) -> anyhow::Result<()> {
        self.service.update_category_group(id, &title)?;
        self.load_categories()?;
        self.load_category_groups()?;
        self.load_budgets()?;
        anyhow::Ok(())
    }

    #[callback]
    fn create_category_group(&self, title: String) -> anyhow::Result<()> {
        let category_group = self.service.create_category_group(&title)?;
        self.state
            .get_category_groups()
            .push_row(category_group.into())
            .map_err(|err| mukwa_core::Error::with_source(&err.to_string(), err))?;
        anyhow::Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use jiff::civil::date;
    use mukwa_core::service::{AccountType, CreateBudgetOpts};

    fn setup() -> crate::Result<(Service, CategoryState<'static>, MainWindow)> {
        i_slint_backend_testing::init_no_event_loop();
        let service = Service::open_in_memory()?;
        let window = MainWindow::new().unwrap();
        bind(&window, &service)?;
        let category_state: CategoryState = window.global();
        let category_state = category_state.as_weak().unwrap();
        Ok((service, category_state, window))
    }

    #[test]
    fn load_values_on_init() -> crate::Result<()> {
        let service = Service::open_in_memory()?;
        let bills = service.create_category_group("Bills")?;
        let needs = service.create_category_group("Needs")?;
        let _groceries = service.create_category("Groceries", needs.id)?;
        let _water = service.create_category("Water", bills.id)?;

        i_slint_backend_testing::init_no_event_loop();
        let window = MainWindow::new().unwrap();
        CategoryController::bind(&window, &service)?;

        let category_state: CategoryState = window.global();
        let categories: Vec<_> = category_state.get_categories().iter().collect();
        let category_groups: Vec<_> = category_state.get_category_groups().iter().collect();

        assert_eq!(category_groups.len(), 3); // Plus the default credit payments group
        assert_eq!(categories.len(), 2);
        assert_eq!(category_groups[1].title, "Bills");
        assert_eq!(category_groups[2].title, "Needs");
        assert_eq!(categories[1].title, "Water");
        assert_eq!(categories[0].title, "Groceries");

        let current_month = category_state.get_current_month();
        assert_eq!(current_month, ZonedDateTime::now().date().into());
        Ok(())
    }

    #[test]
    fn delete_category_group() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let service = Service::open_in_memory()?;
        let group = service.create_category_group("")?;
        service.create_category("", group.id)?;
        let window = MainWindow::new().unwrap();
        bind(&window, &service)?;

        let category_state = window.global::<CategoryState>();
        let groups = category_state.get_category_groups();
        let categories = category_state.get_categories();
        assert_eq!(groups.iter().len(), 2);
        assert_eq!(categories.iter().len(), 1);

        category_state.invoke_delete_category_group(group.id.to_shared_string());

        let categories = category_state.get_categories();
        let groups = category_state.get_category_groups();
        assert_eq!(groups.iter().len(), 1);
        assert_eq!(categories.iter().len(), 0);
        Ok(())
    }

    #[test]
    fn create_category_creates_a_budget_in_current_month() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let service = Service::open_in_memory()?;
        let group = service.create_category_group("")?;
        let window = MainWindow::new().unwrap();
        bind(&window, &service)?;

        let category_state = window.global::<CategoryState>();

        category_state.set_current_month(date(2020, 1, 1).into());
        category_state.invoke_create_category("".to_shared_string(), group.id.to_shared_string());
        let categories = service.fetch_categories()?;
        let budgets = service.fetch_budgets_by_month(date(2020, 1, 1))?;
        assert_eq!(budgets.len(), 1);
        assert_eq!(budgets[0].year, 2020);
        assert_eq!(budgets[0].month, 1);
        assert_eq!(budgets[0].category_id, categories[0].id);
        Ok(())
    }

    #[test]
    fn assign_money() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let service = Service::open_in_memory()?;
        let group = service.create_category_group("")?;
        let category = service.create_category("", group.id)?;
        let _budget = service.create_budget(CreateBudgetOpts {
            amount: Some(Money::new(50)),
            category_id: category.id,
            month: Some(date(2020, 1, 1)),
        })?;
        let window = MainWindow::new().unwrap();
        bind(&window, &service)?;

        let category_state = window.global::<CategoryState>();
        let month = date(2020, 1, 1);
        category_state.set_current_month(month.into());
        category_state.invoke_assign_money(
            category.id.to_shared_string(),
            "500".to_shared_string(),
            month.into(),
        );
        let budgets = category_state.get_budgets();
        let budget = budgets.iter().next().unwrap();
        assert_eq!(budget.amount, Money::new(500).to_shared_string());
        Ok(())
    }

    #[test]
    fn calculate_total_spent() -> crate::Result<()> {
        let (service, category_state, _) = setup()?;
        service.create_account("", AccountType::Cash)?;
        let group = service.create_category_group("")?;
        let category = service.create_category("", group.id)?;
        service
            .create_expense()
            .amount(Money::new(500))
            .category(category.id)
            .submit()?;

        let budget = service.create_budget(CreateBudgetOpts {
            category_id: category.id,
            ..Default::default()
        })?;
        let total = category_state.invoke_total_spent(budget.id.to_shared_string());
        assert_eq!(total, Money::new(500).to_shared_string());
        Ok(())
    }

    #[test]
    fn calculate_total_spent_only_includes_current_month() -> crate::Result<()> {
        let (service, category_state, _) = setup()?;
        service.create_account("", AccountType::Cash)?;
        let group = service.create_category_group("")?;
        let category = service.create_category(Default::default(), group.id)?;
        service
            .create_expense()
            .amount(Money::new(500))
            .category(category.id)
            .submit()?;
        service
            .create_expense()
            .amount(Money::new(500))
            .category(category.id)
            .date(date(1990, 1, 1))
            .submit()?;
        let budget = service.create_budget(CreateBudgetOpts {
            category_id: category.id,
            ..Default::default()
        })?;
        let total = category_state.invoke_total_spent(budget.id.to_shared_string());
        assert_eq!(total, Money::new(500).to_shared_string());
        Ok(())
    }

    #[test]
    fn left_to_spend_negative() -> crate::Result<()> {
        let (service, category_state, _) = setup()?;
        service.create_account("", AccountType::Cash)?;
        let group = service.create_category_group("")?;
        let category = service.create_category("", group.id)?;
        service.create_budget(CreateBudgetOpts {
            category_id: category.id,
            amount: Some(Money::new(200)),
            month: Some(ZonedDateTime::now().date()),
        })?;
        service
            .create_expense()
            .amount(Money::new(500))
            .date(ZonedDateTime::now().date())
            .category(category.id)
            .submit()?;
        let total = category_state.invoke_left_to_spend(
            category.id.to_shared_string(),
            ZonedDateTime::now().date().into(),
        );
        assert_eq!(total, Money::new(-300).to_shared_string());
        Ok(())
    }

    #[test]
    fn get_budget_target() -> crate::Result<()> {
        let (mut service, category_state, _) = setup()?;
        let group = service.create_category_group("")?;
        let category = service.create_category("", group.id)?;

        // Default value when there is no target
        let target = category_state.invoke_get_budget_target(category.id.to_shared_string());
        assert_eq!(target, Money::default().to_shared_string());

        service.set_budget_target(category.id, Money::new(10))?;
        let target = category_state.invoke_get_budget_target(category.id.to_shared_string());
        assert_eq!(target, Money::new(10).to_shared_string());
        Ok(())
    }

    #[test]
    fn create_budget_target() -> crate::Result<()> {
        let (service, category_state, _) = setup()?;
        let group = service.create_category_group("")?;
        let category = service.create_category("", group.id)?;
        category_state
            .invoke_set_budget_target(category.id.to_shared_string(), "500".to_shared_string());
        let target = category_state.invoke_get_budget_target(category.id.to_shared_string());
        assert_eq!(target, Money::new(500).to_shared_string());
        Ok(())
    }

    #[test]
    fn has_budget_target() -> crate::Result<()> {
        let (service, category_state, _) = setup()?;
        let group = service.create_category_group("")?;
        let category = service.create_category("", group.id)?;
        let has_target = category_state.invoke_has_budget_target(category.id.to_shared_string());
        assert!(!has_target);
        category_state
            .invoke_set_budget_target(category.id.to_shared_string(), "500".to_shared_string());
        let has_target = category_state.invoke_has_budget_target(category.id.to_shared_string());
        assert!(has_target);
        Ok(())
    }

    #[test]
    fn delete_budget_target() -> crate::Result<()> {
        let (service, category_state, _) = setup()?;
        let group = service.create_category_group("")?;
        let category = service.create_category("", group.id)?;
        category_state
            .invoke_set_budget_target(category.id.to_shared_string(), "500".to_shared_string());
        category_state.invoke_delete_budget_target(category.id.to_shared_string());
        let has_target = category_state.invoke_has_budget_target(category.id.to_shared_string());
        assert!(!has_target);
        Ok(())
    }

    #[test]
    fn edit_budget_target() -> crate::Result<()> {
        let (service, category_state, _) = setup()?;
        let group = service.create_category_group("")?;
        let category = service.create_category("", group.id)?;
        category_state
            .invoke_set_budget_target(category.id.to_shared_string(), "500".to_shared_string());
        category_state
            .invoke_set_budget_target(category.id.to_shared_string(), "100".to_shared_string());
        let target = category_state.invoke_get_budget_target(category.id.to_shared_string());
        assert_eq!(target, Money::new(100).to_shared_string());
        Ok(())
    }
}
