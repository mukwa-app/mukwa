// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use std::ops::ControlFlow;

use mukwa::ui::{
    self, AccountState, CategoryState, Colors, MainWindow, Settings, TransactionState,
};

use anyhow::{Ok, Result};
use i_slint_backend_testing::{ElementHandle, ElementRoot};
use jiff::civil::date;
use jiff::{ToSpan, ZonedDateTime};

use mukwa::{SettingsStore, controllers};
use mukwa::{init_service, testing::*};
use mukwa_core::fmt::CurrencyFormatter;
use mukwa_core::service::AccountType;
use mukwa_core::{Currency, Money};
use slint::language::ColorScheme;
use slint::platform::{Key, PointerEventButton};
use slint::{ComponentHandle, Model, SharedString, ToSharedString};
use tempfile::tempdir;

#[test]
fn total_spent_all_only_includes_expenses() -> Result<()> {
    i_slint_backend_testing::init_no_event_loop();
    let temp = tempdir()?;
    let service = init_service(temp.path()).unwrap();
    service.create_account("", AccountType::Cash)?;
    service.create_expense().amount(Money::new(200)).submit()?;
    service.create_expense().amount(Money::new(500)).submit()?;
    service
        .create_income()
        .amount(Money::new(10_000))
        .submit()?;
    let settings = SettingsStore::open(temp.path().join("settings.toml"))?;
    let window = MainWindow::new().unwrap();
    controllers::bind_all(&window, &service, &settings)?;
    let account_state = window.global::<ui::AccountState>();
    let total = account_state.invoke_total_spent_all(ZonedDateTime::now().date().into());
    assert_eq!(total, Money::new(700).to_shared_string());
    Ok(())
}

#[test]
fn total_spent_all_filters_by_month() -> Result<()> {
    i_slint_backend_testing::init_no_event_loop();
    let temp = tempdir()?;
    let service = init_service(temp.path()).unwrap();
    service.create_account("", AccountType::Cash)?;
    service
        .create_expense()
        .date(date(2020, 2, 1))
        .amount(Money::new(200))
        .submit()?;
    service
        .create_expense()
        .date(date(2020, 1, 1))
        .amount(Money::new(500))
        .submit()?;

    let date = ui::Date {
        year: 2020,
        month: 1,
        day: 1,
    };
    let window = MainWindow::new().unwrap();
    let settings = SettingsStore::open(temp.path().join("settings.toml"))?;
    controllers::bind_all(&window, &service, &settings)?;
    let account_state = window.global::<ui::AccountState>();
    let total = account_state.invoke_total_spent_all(date);
    assert_eq!(total, Money::new(500).to_shared_string());
    Ok(())
}

#[test]
fn draw_pie_chart_filters_by_date() -> Result<()> {
    i_slint_backend_testing::init_no_event_loop();
    let temp = tempdir()?;
    let service = init_service(temp.path()).unwrap();
    service.create_account("", AccountType::Cash)?;
    let group = service.create_category_group("")?;
    let category = service.create_category("Groceries", group.id)?;

    service
        .create_expense()
        .category(category.id)
        .date(ZonedDateTime::now().date() + 1.month())
        .amount(Money::new(100))
        .submit()?;
    service
        .create_expense()
        .category(category.id)
        .date(ZonedDateTime::now().date())
        .amount(Money::new(500))
        .submit()?;
    service
        .create_expense()
        .category(category.id)
        .date(ZonedDateTime::now().date() - 1.month())
        .amount(Money::new(200))
        .submit()?;

    let window = MainWindow::new().unwrap();
    let settings = SettingsStore::open(temp.path().join("settings.toml"))?;
    controllers::bind_all(&window, &service, &settings)?;
    let analytics = window.global::<ui::AnalyticsApi>();
    let date = ZonedDateTime::now().date() - 1.month();
    let slices = analytics.invoke_draw_pie_chart(500.0, 500.0, date.into());
    let slice = slices.iter().next().unwrap();

    assert_eq!(slices.iter().len(), 1);
    assert_eq!(slice.amount, Money::new(200).to_shared_string());
    Ok(())
}

#[test]
fn draw_pie_chart_sorts_categories() -> Result<()> {
    i_slint_backend_testing::init_no_event_loop();
    let temp = tempdir()?;
    let service = init_service(temp.path()).unwrap();
    service.create_account("", AccountType::Cash)?;
    let group = service.create_category_group("")?;
    let groceries = service.create_category("Groceries", group.id)?;
    let electricity = service.create_category("Electricity", group.id)?;
    let water = service.create_category("Water Bill", group.id)?;

    service
        .create_expense()
        .category(groceries.id)
        .amount(Money::new(500))
        .submit()?;
    service
        .create_expense()
        .category(water.id)
        .amount(Money::new(200))
        .submit()?;
    service
        .create_expense()
        .category(electricity.id)
        .amount(Money::new(70))
        .submit()?;

    let window = MainWindow::new().unwrap();
    let settings = SettingsStore::open(temp.path().join("settings.toml"))?;
    controllers::bind_all(&window, &service, &settings)?;
    let analytics = window.global::<ui::AnalyticsApi>();
    let pie_slices =
        analytics.invoke_draw_pie_chart(500.0, 500.0, ZonedDateTime::now().date().into());
    let mut slices = pie_slices.iter();

    assert_eq!(slices.len(), 3);

    let groceries_slice = slices.next().unwrap();
    let water_slice = slices.next().unwrap();
    let electricity_slice = slices.next().unwrap();

    assert_eq!(groceries_slice.amount, Money::new(500).to_shared_string());
    assert_eq!(groceries_slice.label, "Groceries");
    assert_eq!(water_slice.amount, Money::new(200).to_shared_string());
    assert_eq!(water_slice.label, "Water Bill");
    assert_eq!(electricity_slice.amount, Money::new(70).to_shared_string());
    assert_eq!(electricity_slice.label, "Electricity");
    Ok(())
}

#[test]
fn switch_pages() -> Result<()> {
    let (app, _) = setup()?;

    let transaction_page = ElementHandle::find_by_element_type_name(&app, "TransactionPage").next();
    let spending_page = ElementHandle::find_by_element_type_name(&app, "SpendingPage").next();
    let analytics_page = ElementHandle::find_by_element_type_name(&app, "AnalyticsPage").next();
    assert!(transaction_page.is_some());
    assert!(spending_page.is_none());
    assert!(analytics_page.is_none());

    ElementHandle::find_by_accessible_label(&app, "Spending")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let transaction_page = ElementHandle::find_by_element_type_name(&app, "TransactionPage").next();
    let spending_page = ElementHandle::find_by_element_type_name(&app, "SpendingPage").next();
    let analytics_page = ElementHandle::find_by_element_type_name(&app, "AnalyticsPage").next();
    assert!(spending_page.is_some());
    assert!(transaction_page.is_none());
    assert!(analytics_page.is_none());

    ElementHandle::find_by_accessible_label(&app, "Analytics")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let transaction_page = ElementHandle::find_by_element_type_name(&app, "TransactionPage").next();
    let spending_page = ElementHandle::find_by_element_type_name(&app, "SpendingPage").next();
    let analytics_page = ElementHandle::find_by_element_type_name(&app, "AnalyticsPage").next();
    assert!(analytics_page.is_some());
    assert!(transaction_page.is_none());
    assert!(spending_page.is_none());

    ElementHandle::find_by_accessible_label(&app, "All accounts")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let transaction_page = ElementHandle::find_by_element_type_name(&app, "TransactionPage").next();
    let spending_page = ElementHandle::find_by_element_type_name(&app, "SpendingPage").next();
    let analytics_page = ElementHandle::find_by_element_type_name(&app, "AnalyticsPage").next();
    assert!(transaction_page.is_some());
    assert!(spending_page.is_none());
    assert!(analytics_page.is_none());
    Ok(())
}

#[test]
fn create_account_helper_text() -> Result<()> {
    let (app, _) = setup()?;
    let account_state: AccountState = app.global();

    let helper_text =
        "Create your first account. You can import transactions or add them manually.";
    let accounts: Vec<_> = account_state.get_accounts().iter().collect();
    assert!(accounts.is_empty());

    let page = ElementHandle::find_by_element_type_name(&app, "TransactionPage")
        .next()
        .unwrap();

    assert!(
        page.query_descendants()
            .match_predicate(|element| {
                element.accessible_label() == Some(helper_text.to_shared_string())
            })
            .find_first()
            .is_some()
    );

    page.query_descendants()
        .match_predicate(|element| {
            element.accessible_label() == Some("Create account".to_shared_string())
        })
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    ElementHandle::find_by_element_id(&app, "CreateAccountDialog::name")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    i_slint_backend_testing::send_keyboard_string_sequence(&app, &SharedString::from("My account"));

    ElementHandle::find_by_element_id(&app, "CreateAccountDialog::create-account")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let accounts: Vec<_> = account_state.get_accounts().iter().collect();
    assert_eq!(accounts[0].name, "My account".to_shared_string());

    assert!(
        page.query_descendants()
            .match_predicate(|element| {
                element.accessible_label() == Some(helper_text.to_shared_string())
            })
            .find_first()
            .is_none()
    );
    Ok(())
}

#[test]
fn accounts_shown_in_sidebar() -> Result<()> {
    let (app, _) = setup()?;
    let settings = app.global::<Settings>();
    let account_state: AccountState = app.global();
    settings.invoke_set_currency_code("JPY".to_shared_string());

    account_state.invoke_create_account(
        "Cash Account".to_shared_string(),
        ui::AccountType::Cash,
        "100".to_shared_string(),
    );
    account_state.invoke_create_account(
        "Credit Account".to_shared_string(),
        ui::AccountType::Credit,
        "550".to_shared_string(),
    );

    let account_list_items: Vec<_> =
        ElementHandle::find_by_element_type_name(&app, "AccountListItem").collect();
    assert_eq!(account_list_items.len(), 2);

    let cash_account = &account_list_items[0]
        .query_descendants()
        .match_type_name("Text")
        .find_all();
    let credit_account = &account_list_items[1]
        .query_descendants()
        .match_type_name("Text")
        .find_all();
    let mut formatter = CurrencyFormatter::new();
    formatter.set_currency(Currency::JPY);

    assert_eq!(cash_account[0].accessible_label().unwrap(), "Cash Account");
    // For cash accounts starting balance is an income
    assert_eq!(
        cash_account[1].accessible_label().unwrap(),
        formatter.format_money(Money::new(100))?.to_shared_string()
    );
    assert_eq!(
        credit_account[0].accessible_label().unwrap(),
        "Credit Account"
    );
    // For credit accounts starting balance is an expense
    assert_eq!(
        credit_account[1].accessible_label().unwrap(),
        formatter.format_money(Money::new(-550))?.to_shared_string()
    );
    Ok(())
}

#[test]
fn create_account_popup() -> Result<()> {
    let (app, _) = setup()?;
    let account_state: AccountState = app.global();
    let transaction_state: TransactionState = app.global();
    let category_state: CategoryState = app.global();

    ElementHandle::find_by_accessible_label(&app, "Create account")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    ElementHandle::find_by_element_id(&app, "CreateAccountDialog::name")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    i_slint_backend_testing::send_keyboard_string_sequence(&app, &SharedString::from("My account"));
    i_slint_backend_testing::send_keyboard_string_sequence(&app, &SharedString::from(Key::Tab));
    i_slint_backend_testing::send_keyboard_string_sequence(&app, &SharedString::from("500"));

    let account_combobox =
        ElementHandle::find_by_element_id(&app, "CreateAccountDialog::account-type")
            .next()
            .unwrap();

    account_combobox.mock_single_click(PointerEventButton::Left);
    account_combobox.visit_descendants(|element| {
        if let Some(value) = element.accessible_value()
            && value == "credit"
        {
            element.mock_single_click(PointerEventButton::Left);
            return ControlFlow::Break(element);
        }
        ControlFlow::<ElementHandle>::Continue(())
    });

    ElementHandle::find_by_element_id(&app, "CreateAccountDialog::create-account")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let accounts: Vec<_> = account_state.get_accounts().iter().collect();
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].name, "My account");
    assert_eq!(accounts[0].account_type, ui::AccountType::Credit);

    let transactions: Vec<_> = transaction_state.get_transactions().iter().collect();
    assert_eq!(transactions.len(), 1);
    assert_eq!(transactions[0].amount, Money::new(500).to_shared_string());
    assert_eq!(transactions[0].account_id, accounts[0].id);

    let categories: Vec<_> = category_state.get_categories().iter().collect();
    assert_eq!(categories.len(), 1);
    assert_eq!(categories[0].account_id, accounts[0].id);
    assert_eq!(categories[0].title, accounts[0].name);
    Ok(())
}

#[cfg(all(not(target_os = "windows"), not(target_os = "linux")))]
#[test]
fn title_bar_hidden() -> Result<()> {
    let (app, _) = setup()?;

    assert!(
        ElementHandle::find_by_element_type_name(&app, "TitleBar")
            .next()
            .is_none()
    );
    Ok(())
}

#[cfg(target_os = "windows")]
#[test]
fn title_bar_shows_update_state() -> Result<()> {
    let (app, _) = setup()?;

    let title_bar = ElementHandle::find_by_element_type_name(&app, "TitleBar")
        .next()
        .unwrap();
    assert!(
        title_bar
            .query_descendants()
            .match_accessible_label("Downloading update")
            .find_first()
            .is_none()
    );
    assert!(
        title_bar
            .query_descendants()
            .match_type_name("ProgressBar")
            .find_first()
            .is_none()
    );

    let updater: ui::AutoUpdater = app.global();
    updater.set_update_state(ui::AutoUpdaterState::Downloading);
    assert!(
        title_bar
            .query_descendants()
            .match_accessible_label("Downloading update")
            .find_first()
            .is_some()
    );

    updater.set_download_progress(0.8);
    let progress_bar = title_bar
        .query_descendants()
        .match_type_name("ProgressBar")
        .find_first()
        .unwrap();
    assert_eq!(progress_bar.accessible_value().unwrap(), "0.8");

    updater.set_update_state(ui::AutoUpdaterState::Ready);
    assert!(
        title_bar
            .query_descendants()
            .match_accessible_label("Update & Restart")
            .find_first()
            .is_some()
    );
    Ok(())
}

#[test]
fn change_color_scheme() -> Result<()> {
    let (app, _) = setup()?;
    let colors: Colors = app.global();
    let settings: Settings = app.global();
    settings.set_color_scheme(ColorScheme::Light);
    let root_element = app.root_element();
    root_element.find_by_accessible_label("Settings").click();
    root_element.find_by_accessible_label("Appearance").click();

    let appearance = root_element.find_by_type_name("AppearanceSettings");
    assert!(
        appearance
            .query_descendants()
            .match_accessible_label("Theme")
            .find_first()
            .is_some()
    );

    appearance.find_by_accessible_label("Light").click();
    appearance.find_by_accessible_label("Dark").click();
    assert_eq!(settings.get_color_scheme(), ColorScheme::Dark);
    assert_eq!(colors.get_scheme(), ColorScheme::Dark);

    appearance.find_by_accessible_label("Dark").click();
    appearance.find_by_accessible_label("Light").click();
    assert_eq!(settings.get_color_scheme(), ColorScheme::Light);
    assert_eq!(colors.get_scheme(), ColorScheme::Light);
    Ok(())
}

#[test]
fn date_format_setting() -> anyhow::Result<()> {
    let (app, _) = setup()?;
    let settings: Settings = app.global();
    let root_element = app.root_element();
    root_element.find_by_accessible_label("Settings").click();

    let general_settings = root_element.find_by_type_name("GeneralSettings");
    let comboboxes = general_settings.find_all_by_type_name("ComboBox");
    let format_combobox = &comboboxes[1];
    format_combobox.invoke_accessible_expand_action();

    let option = format_combobox.find_by_type_name("ComboBoxListItem");
    let format = option.accessible_value().unwrap();
    option.click();
    assert_eq!(settings.get_date_format(), format);
    anyhow::Ok(())
}
