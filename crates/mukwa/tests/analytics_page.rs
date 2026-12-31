// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use i_slint_backend_testing::{ElementHandle, ElementRoot};
use jiff::{ToSpan, ZonedDateTime, civil::date};
use mukwa::testing::{ElementHandleExt, assert_exists};
use mukwa::ui::{
    AccountState, AnalyticsApi, CategoryState, CreateTransactionOpts, MainWindow, Settings,
    TransactionState,
};
use mukwa_core::create_test_db;
use mukwa_core::service::{Service, TransactionKind};
use mukwa_core::{Currency, Money, fmt::CurrencyFormatter, service::AccountType};
use slint::{ComponentHandle, Model, SharedString, ToSharedString, platform::PointerEventButton};
use slint::{Global, PhysicalSize};

use anyhow::{Ok, Result};
use mukwa::{SettingsStore, controllers};

pub fn setup() -> Result<(MainWindow, Service)> {
    i_slint_backend_testing::init_no_event_loop();
    let service = Service::new(create_test_db());
    let app = MainWindow::new().unwrap();
    let settings = SettingsStore::open_in_memory();
    controllers::bind_all(&app, &service, &settings)?;
    let window = app.window();
    window.set_size(PhysicalSize::new(1500, 1500));
    Ok((app, service))
}

#[test]
fn page_title() -> Result<()> {
    let (app, _) = setup()?;
    ElementHandle::find_by_accessible_label(&app, "Analytics")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    assert!(
        ElementHandle::find_by_accessible_label(&app, "Spending chart")
            .next()
            .is_some()
    );

    Ok(())
}

#[test]
fn sidebar_title() -> Result<()> {
    let (app, _) = setup()?;
    ElementHandle::find_by_accessible_label(&app, "Analytics")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);
    let sidebar = ElementHandle::find_by_element_type_name(&app, "SideBar")
        .next()
        .unwrap();

    assert!(
        sidebar
            .query_descendants()
            .match_accessible_label("Category")
            .find_first()
            .is_some()
    );
    assert!(
        sidebar
            .query_descendants()
            .match_accessible_label("Total spent")
            .find_first()
            .is_some()
    );
    Ok(())
}

#[test]
fn sidebar_no_transactions_in_current_month() -> Result<()> {
    let (app, service) = setup()?;
    service.create_account("", AccountType::Cash)?;
    let group = service.create_category_group("")?;
    let c1 = service.create_category("Rent", group.id)?;
    service
        .create_expense()
        .category(c1.id)
        .date(date(2020, 2, 1))
        .amount(Money::new(25))
        .submit()?;
    service
        .create_expense()
        .category(c1.id)
        .date(date(2019, 12, 31))
        .amount(Money::new(50))
        .submit()?;

    let analytics_api: AnalyticsApi = app.global();
    analytics_api.set_current_date(date(2020, 1, 1).into());

    ElementHandle::find_by_accessible_label(&app, "Analytics")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);
    let sidebar = ElementHandle::find_by_element_type_name(&app, "SideBar")
        .next()
        .unwrap();

    let category_items = sidebar
        .query_descendants()
        .match_type_name("CategoryItem")
        .find_all();

    assert_eq!(category_items.len(), 0);
    Ok(())
}

#[test]
fn month_switch() -> Result<()> {
    let (app, _) = setup()?;
    let analytics: AnalyticsApi = app.global();
    assert_eq!(
        analytics.get_current_date(),
        ZonedDateTime::now().date().into()
    );

    ElementHandle::find_by_accessible_label(&app, "Analytics")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let month_switch = ElementHandle::find_by_element_type_name(&app, "MonthSwitch")
        .next()
        .unwrap();

    month_switch
        .query_descendants()
        .match_accessible_label("Previous month")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);
    assert_eq!(
        analytics.get_current_date(),
        ZonedDateTime::now().date().saturating_sub(1.month()).into()
    );

    month_switch
        .query_descendants()
        .match_accessible_label("Today")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);
    assert_eq!(
        analytics.get_current_date(),
        ZonedDateTime::now().date().into()
    );
    assert!(
        month_switch
            .query_descendants()
            .match_accessible_label("Today")
            .find_first()
            .is_none()
    );

    month_switch
        .query_descendants()
        .match_accessible_label("Next month")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    assert_eq!(
        analytics.get_current_date(),
        ZonedDateTime::now().date().saturating_add(1.month()).into()
    );

    analytics.set_current_date(date(2026, 12, 1).into());
    month_switch
        .query_descendants()
        .match_accessible_label("Next month")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);
    assert_eq!(analytics.get_current_date(), date(2027, 1, 1).into());

    analytics.set_current_date(date(2026, 1, 1).into());
    month_switch
        .query_descendants()
        .match_accessible_label("Previous month")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);
    assert_eq!(analytics.get_current_date(), date(2025, 12, 1).into());

    assert!(
        month_switch
            .query_descendants()
            .match_accessible_label("Dec 2025")
            .find_first()
            .is_some()
    );
    Ok(())
}

#[test]
fn total_spent_excludes_starting_balance() -> Result<()> {
    let (app, service) = setup()?;
    let settings: Settings = app.global();
    settings.set_currency_code("USD".to_shared_string());
    service.create_account("", AccountType::Cash)?;
    service
        .create_expense()
        .kind(TransactionKind::StartingBalance)
        .amount(Money::new(250))
        .submit()?;
    service.create_expense().amount(Money::new(100)).submit()?;

    ElementHandle::find_by_accessible_label(&app, "Analytics")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let pie_chart = ElementHandle::find_by_element_type_name(&app, "PieChart")
        .next()
        .unwrap();

    let outer_total_spent = pie_chart
        .query_descendants()
        .match_id("PieChart::total-spent")
        .find_first()
        .unwrap();
    let inner_total_spent = pie_chart
        .query_descendants()
        .match_id("PieChart::inner-total-spent")
        .find_first()
        .unwrap();
    let mut formatter = CurrencyFormatter::new();
    formatter.set_currency(Currency::USD);

    assert!(
        outer_total_spent
            .query_descendants()
            .match_accessible_label(formatter.format_money(Money::new(100))?)
            .find_first()
            .is_some()
    );
    assert!(
        inner_total_spent
            .query_descendants()
            .match_accessible_label(formatter.format_money(Money::new(100))?)
            .find_first()
            .is_some()
    );
    Ok(())
}

#[test]
fn total_spent_updates_with_category_filter() -> Result<()> {
    let (app, service) = setup()?;
    let category_state: CategoryState = app.global();
    let transaction_state: TransactionState = app.global();
    let settings: Settings = app.global();
    settings.set_currency_code("USD".to_shared_string());
    service.create_account("", AccountType::Cash)?;
    let group = service.create_category_group("")?;
    category_state.invoke_create_category(
        "Entertainment".to_shared_string(),
        group.id.to_shared_string(),
    );
    category_state
        .invoke_create_category("Transport".to_shared_string(), group.id.to_shared_string());

    let categories: Vec<_> = category_state.get_categories().iter().collect();
    transaction_state.invoke_create_transaction(CreateTransactionOpts {
        category_id: categories[0].id.clone(),
        outflow: SharedString::from("500"),
        ..Default::default()
    });
    transaction_state.invoke_create_transaction(CreateTransactionOpts {
        category_id: categories[1].id.clone(),
        outflow: SharedString::from("10"),
        ..Default::default()
    });

    ElementHandle::find_by_accessible_label(&app, "Analytics")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let pie_chart = ElementHandle::find_by_element_type_name(&app, "PieChart")
        .next()
        .unwrap();

    let mut formater = CurrencyFormatter::new();
    formater.set_currency(Currency::USD);

    let amount = formater.format_money(Money::new(510)).unwrap();
    let text_elements = pie_chart
        .query_descendants()
        .match_type_name("Text")
        .match_predicate(move |element| {
            element.accessible_label() == Some(amount.to_shared_string())
        })
        .find_all();

    assert_eq!(text_elements.len(), 2);

    ElementHandle::find_by_accessible_label(&app, "All categories")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    ElementHandle::find_by_element_type_name(&app, "Checkbox")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let amount = formater.format_money(Money::new(10))?;
    let text_elements = pie_chart
        .query_descendants()
        .match_type_name("Text")
        .match_predicate(move |element| {
            element.accessible_label() == Some(amount.to_shared_string())
        })
        .find_all();
    assert_eq!(text_elements.len(), 2);
    Ok(())
}

#[test]
fn categories_shown_in_sidebar() -> Result<()> {
    let (app, service) = setup()?;
    let category_state: CategoryState = app.global();
    let transaction_state: TransactionState = app.global();
    let settings: Settings = app.global();
    settings.set_currency_code("USD".to_shared_string());
    service.create_account("", AccountType::Cash)?;
    let group = service.create_category_group("")?;
    category_state.invoke_create_category(
        "Entertainment".to_shared_string(),
        group.id.to_shared_string(),
    );
    category_state
        .invoke_create_category("Transport".to_shared_string(), group.id.to_shared_string());

    let categories: Vec<_> = category_state.get_categories().iter().collect();
    transaction_state.invoke_create_transaction(CreateTransactionOpts {
        category_id: categories[0].id.clone(),
        outflow: SharedString::from("10"),
        ..Default::default()
    });
    transaction_state.invoke_create_transaction(CreateTransactionOpts {
        category_id: categories[0].id.clone(),
        outflow: SharedString::from("20"),
        ..Default::default()
    });
    transaction_state.invoke_create_transaction(CreateTransactionOpts {
        category_id: categories[1].id.clone(),
        outflow: SharedString::from("70"),
        ..Default::default()
    });

    ElementHandle::find_by_accessible_label(&app, "Analytics")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let sidebar = ElementHandle::find_by_element_type_name(&app, "SideBar")
        .next()
        .unwrap();

    let category_items = sidebar
        .query_descendants()
        .match_type_name("CategoryItem")
        .find_all();
    assert_eq!(category_items.len(), 2);

    let mut formater = CurrencyFormatter::new();
    formater.set_currency(Currency::USD);

    assert_eq!(
        category_items[0]
            .query_descendants()
            .match_id("CategoryItem::label")
            .find_first()
            .unwrap()
            .accessible_label()
            .unwrap(),
        "Transport".to_shared_string()
    );
    assert_eq!(
        category_items[0]
            .query_descendants()
            .match_id("CategoryItem::amount")
            .find_first()
            .unwrap()
            .accessible_label()
            .unwrap(),
        formater.format_money(Money::new(70))?.to_shared_string()
    );
    assert_eq!(
        category_items[0]
            .query_descendants()
            .match_id("CategoryItem::percent")
            .find_first()
            .unwrap()
            .accessible_label()
            .unwrap(),
        "70%".to_shared_string()
    );
    assert_eq!(
        category_items[1]
            .query_descendants()
            .match_id("CategoryItem::label")
            .find_first()
            .unwrap()
            .accessible_label()
            .unwrap(),
        "Entertainment".to_shared_string()
    );
    assert_eq!(
        category_items[1]
            .query_descendants()
            .match_id("CategoryItem::amount")
            .find_first()
            .unwrap()
            .accessible_label()
            .unwrap(),
        formater.format_money(Money::new(30))?.to_shared_string()
    );
    assert_eq!(
        category_items[1]
            .query_descendants()
            .match_id("CategoryItem::percent")
            .find_first()
            .unwrap()
            .accessible_label()
            .unwrap(),
        "30%".to_shared_string()
    );
    Ok(())
}

#[test]
fn less_than_one_percent_label() -> Result<()> {
    let (app, service) = setup()?;
    let category_state: CategoryState = app.global();
    let transaction_state: TransactionState = app.global();
    let settings: Settings = app.global();
    settings.set_currency_code("USD".to_shared_string());
    service.create_account("", AccountType::Cash)?;
    let group = service.create_category_group("")?;
    category_state.invoke_create_category(
        "Entertainment".to_shared_string(),
        group.id.to_shared_string(),
    );
    category_state
        .invoke_create_category("Transport".to_shared_string(), group.id.to_shared_string());

    let categories: Vec<_> = category_state.get_categories().iter().collect();
    transaction_state.invoke_create_transaction(CreateTransactionOpts {
        category_id: categories[0].id.clone(),
        outflow: SharedString::from("0.5"),
        ..Default::default()
    });
    transaction_state.invoke_create_transaction(CreateTransactionOpts {
        category_id: categories[1].id.clone(),
        outflow: SharedString::from("70"),
        ..Default::default()
    });

    ElementHandle::find_by_accessible_label(&app, "Analytics")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let sidebar = ElementHandle::find_by_element_type_name(&app, "SideBar")
        .next()
        .unwrap();

    let category_items = sidebar
        .query_descendants()
        .match_type_name("CategoryItem")
        .find_all();

    let mut formater = CurrencyFormatter::new();
    formater.set_currency(Currency::USD);
    assert_eq!(
        category_items[1]
            .query_descendants()
            .match_id("CategoryItem::percent")
            .find_first()
            .unwrap()
            .accessible_label()
            .unwrap(),
        "<1%".to_shared_string()
    );
    Ok(())
}

#[test]
fn category_filter_helper_text() -> Result<()> {
    let (app, service) = setup()?;
    service.create_account("", AccountType::Cash)?;
    let group = service.create_category_group("")?;

    let category_state: CategoryState = app.global();
    category_state.invoke_create_category(
        "Entertainment".to_shared_string(),
        group.id.to_shared_string(),
    );
    category_state.invoke_create_category("Gaming".to_shared_string(), group.id.to_shared_string());
    category_state
        .invoke_create_category("Transport".to_shared_string(), group.id.to_shared_string());

    let root_element = app.root_element();
    root_element.find_by_accessible_label("Analytics").click();

    let category_filter = root_element.find_by_type_name("CategoryFilter");
    category_filter.click();

    let checkboxes = category_filter.find_all_by_type_name("Checkbox");
    assert_eq!(checkboxes.len(), 3);
    assert!(
        category_filter
            .query_descendants()
            .match_predicate(move |element| {
                element.accessible_label() == Some("All categories".to_shared_string())
            })
            .find_first()
            .is_some()
    );

    checkboxes[0].invoke_accessible_default_action();
    assert!(
        category_filter
            .query_descendants()
            .match_predicate(move |element| {
                element.accessible_label() == Some("2 categories".to_shared_string())
            })
            .find_first()
            .is_some()
    );

    checkboxes[1].invoke_accessible_default_action();
    assert!(
        category_filter
            .query_descendants()
            .match_predicate(move |element| {
                element.accessible_label() == Some("1 category".to_shared_string())
            })
            .find_first()
            .is_some()
    );

    checkboxes[2].invoke_accessible_default_action();
    assert!(
        category_filter
            .query_descendants()
            .match_predicate(move |element| {
                element.accessible_label() == Some("0 categories".to_shared_string())
            })
            .find_first()
            .is_some()
    );
    Ok(())
}

#[test]
fn bar_chart_shows_net_worth() -> anyhow::Result<()> {
    let (app, service) = setup()?;
    let cash_account = service.create_account("", AccountType::Cash)?;
    let credit_account = service.create_account("", AccountType::Credit)?;
    service
        .create_income()
        .account(cash_account.id)
        .amount(Money::new(500))
        .submit()?;
    service
        .create_expense()
        .account(credit_account.id)
        .amount(Money::new(200))
        .submit()?;

    let account_state = AccountState::get(&app);
    account_state.invoke_load_accounts();

    let root_element = app.root_element();
    root_element.find_by_accessible_label("Analytics").click();
    root_element.find_by_accessible_label("Net worth").click();

    let net_worth_section = root_element.find_by_type_name("NetWorth");
    assert_exists(&net_worth_section, "Net Worth");

    let settings = Settings::get(&app);
    settings.set_currency_code("CAD".to_shared_string());
    let formatter = CurrencyFormatter::with_currency(Currency::CAD);

    let net_worth = net_worth_section.find_by_id("NetWorth::net-worth");
    assert_eq!(
        net_worth.accessible_label().unwrap(),
        formatter.format_money(Money::new(300))?.as_str()
    );
    anyhow::Ok(())
}

#[test]
fn bar_chart_month_labels() -> anyhow::Result<()> {
    let (app, service) = setup()?;
    let cash_account = service.create_account("", AccountType::Cash)?;
    let credit_account = service.create_account("", AccountType::Credit)?;
    service
        .create_income()
        .account(cash_account.id)
        .date(date(2026, 11, 17))
        .amount(Money::new(500))
        .submit()?;
    service
        .create_expense()
        .account(credit_account.id)
        .amount(Money::new(200))
        .date(date(2026, 12, 1))
        .submit()?;

    let root_element = app.root_element();
    root_element.find_by_accessible_label("Analytics").click();
    root_element.find_by_accessible_label("Net worth").click();

    let net_worth_section = root_element.find_by_type_name("NetWorth");
    assert_exists(&net_worth_section, "11/2026");
    assert_exists(&net_worth_section, "12/2026");
    anyhow::Ok(())
}

#[test]
fn bar_chart_does_not_panic_with_no_accounts() -> anyhow::Result<()> {
    let (app, _) = setup()?;
    let root_element = app.root_element();
    root_element.find_by_accessible_label("Analytics").click();
    root_element.find_by_accessible_label("Net worth").click();
    anyhow::Ok(())
}

#[test]
fn bar_chart_does_not_panic_with_no_transactions() -> anyhow::Result<()> {
    let (app, service) = setup()?;
    let _ = service.create_account("", AccountType::Cash)?;

    let root_element = app.root_element();
    root_element.find_by_accessible_label("Analytics").click();
    root_element.find_by_accessible_label("Net worth").click();
    anyhow::Ok(())
}
