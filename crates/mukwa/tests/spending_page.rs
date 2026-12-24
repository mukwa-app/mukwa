// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use i_slint_backend_testing::{
    ElementHandle, ElementRoot, send_key_combo, send_keyboard_string_sequence,
};
use jiff::civil::Date;
use jiff::{ToSpan, ZonedDateTime};
use mukwa::testing::{self, ElementHandleExt, find_by_accessible_label, find_by_type_name};
use mukwa::ui::{CategoryState, MainWindow, Settings};
use mukwa::{SettingsStore, controllers};
use mukwa_core::service::{AccountType, CreateBudgetOpts};
use mukwa_core::{Currency, Money, fmt::CurrencyFormatter, service::Service};
use mukwa_core::{DateExt, create_test_db};
use slint::{
    ComponentHandle, Model, PhysicalSize, SharedString, ToSharedString,
    platform::{Key, PointerEventButton},
};

use anyhow::{Ok, Result};

fn setup() -> Result<(MainWindow, Service)> {
    i_slint_backend_testing::init_no_event_loop();
    let service = Service::new(create_test_db());
    let app = MainWindow::new().unwrap();
    let window = app.window();
    window.set_size(PhysicalSize::new(1500, 1500));
    let settings = SettingsStore::open_in_memory();
    controllers::bind_all(&app, &service, &settings)?;

    ElementHandle::find_by_accessible_label(&app, "Spending")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    Ok((app, service))
}

/// Asserts that an element with the accessible label exists.
fn assert_exists(handle: &ElementHandle, accessible_label: &str) {
    // TODO:
    // To make this more generic without having to write extra function,
    // this function could accept an Into<Parameter> that could be any
    // one of the following
    // - &str: For accessible labels
    // - ElementId: For accessible ids
    // - slint::AccessibleRole: For accessible roles

    let element = handle
        .query_descendants()
        .match_accessible_label(accessible_label)
        .find_first();
    assert!(
        element.is_some(),
        "No element with accessible label '{}' was not found",
        accessible_label
    );
}

/// Asserts that an element with the accessible label does not exist.
fn assert_not_exists(handle: &ElementHandle, accessible_label: &str) {
    let element = handle
        .query_descendants()
        .match_accessible_label(accessible_label)
        .find_first();
    assert!(
        element.is_none(),
        "Element with accessible label '{}' exists",
        accessible_label
    );
}

/// Opens the budget target form, enters the `amount` in the text field and creates a new
/// budget target.
///
/// Only works if the `SpendingPageSideBar` is already open.
#[track_caller]
fn create_budget_target(app: &MainWindow, amount: Money) {
    let root_element = app.root_element();
    let sidebar = root_element.find_by_type_name("SpendingPageSideBar");
    sidebar.find_by_accessible_label("Create target").click();
    i_slint_backend_testing::send_keyboard_string_sequence(app, &amount.to_string());
    sidebar.find_by_accessible_label("Save target").click();
}

#[test]
fn rename_category_group() -> Result<()> {
    let (app, service) = setup()?;
    service.create_category_group("Bills")?;
    let state: CategoryState = app.global();
    state.invoke_load_state();

    let root_element = app.root_element();
    let group_items = root_element.find_all_by_type_name("CategoryGroupItem");
    let text_field = group_items[1].find_by_id("CategoryGroupItem::group-text-field");
    text_field.click();

    // Clear the text field
    text_field.click();
    text_field.click();
    send_key_combo(&app, [Key::Delete]);
    send_keyboard_string_sequence(&app, "Wants");
    send_key_combo(&app, [Key::Return]);

    let groups: Vec<_> = state.get_category_groups().iter().collect();
    assert_eq!(groups[1].title, "Wants");

    let group_items = root_element.find_all_by_type_name("CategoryGroupItem");
    assert!(
        group_items[1]
            .find_by_id("CategoryGroupItem::group-text-field")
            .query_descendants()
            .match_accessible_label("Wants")
            .find_first()
            .is_some(),
        "Text in text field did not change"
    );
    Ok(())
}

#[test]
fn edit_budget_target() -> Result<()> {
    let (app, _) = setup()?;
    let category_state: CategoryState = app.global();
    category_state.invoke_create_category_group(SharedString::new());
    let groups: Vec<_> = category_state.get_category_groups().iter().collect();
    category_state.invoke_create_category(SharedString::from("Rent"), groups[1].id.clone());

    ElementHandle::find_by_element_type_name(&app, "CategoryItem")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    create_budget_target(&app, Money::new(50));

    let sidebar = ElementHandle::find_by_element_type_name(&app, "SpendingPageSideBar")
        .next()
        .unwrap();

    sidebar
        .query_descendants()
        .match_accessible_label("Edit target")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let edit_form = sidebar
        .query_descendants()
        .match_type_name("EditBudgetTarget")
        .find_first()
        .unwrap();

    edit_form
        .query_descendants()
        .match_type_name("TextField")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);
    i_slint_backend_testing::send_keyboard_string_sequence(&app, "750");

    sidebar
        .query_descendants()
        .match_accessible_label("Save target")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    assert!(
        sidebar
            .query_descendants()
            .match_type_name("EditBudgetTarget")
            .find_first()
            .is_none()
    );

    let category = category_state.get_categories().iter().next().unwrap();
    let target = category_state.invoke_get_budget_target(category.id);
    assert_eq!(target, Money::new(750).to_shared_string());
    Ok(())
}

#[test]
fn delete_budget_target() -> Result<()> {
    let (app, _) = setup()?;
    let category_state: CategoryState = app.global();
    category_state.invoke_create_category_group(SharedString::new());
    let groups: Vec<_> = category_state.get_category_groups().iter().collect();
    category_state.invoke_create_category(SharedString::from("Rent"), groups[1].id.clone());

    ElementHandle::find_by_element_type_name(&app, "CategoryItem")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    create_budget_target(&app, Money::new(50));

    let sidebar = ElementHandle::find_by_element_type_name(&app, "SpendingPageSideBar")
        .next()
        .unwrap();

    sidebar
        .query_descendants()
        .match_accessible_label("Edit target")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let edit_form = sidebar
        .query_descendants()
        .match_type_name("EditBudgetTarget")
        .find_first()
        .unwrap();

    edit_form
        .query_descendants()
        .match_accessible_label("Delete target")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    assert!(
        sidebar
            .query_descendants()
            .match_type_name("EditBudgetTarget")
            .find_first()
            .is_none()
    );

    let category = category_state.get_categories().iter().next().unwrap();
    assert!(!category_state.invoke_has_budget_target(category.id));

    let helper_text =
        "A budget target is an estimate of how much you want to assign to a category each month.";
    assert!(
        sidebar
            .query_descendants()
            .match_accessible_label(helper_text)
            .find_first()
            .is_some()
    );
    Ok(())
}

#[test]
fn cancel_edit_budget_target_form() -> Result<()> {
    let (app, _) = setup()?;
    let category_state: CategoryState = app.global();
    category_state.invoke_create_category_group(SharedString::new());
    let groups: Vec<_> = category_state.get_category_groups().iter().collect();
    category_state.invoke_create_category(SharedString::from("Rent"), groups[1].id.clone());

    ElementHandle::find_by_element_type_name(&app, "CategoryItem")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    create_budget_target(&app, Money::new(50));

    let sidebar = ElementHandle::find_by_element_type_name(&app, "SpendingPageSideBar")
        .next()
        .unwrap();

    sidebar
        .query_descendants()
        .match_accessible_label("Edit target")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let edit_form = sidebar
        .query_descendants()
        .match_type_name("EditBudgetTarget")
        .find_first()
        .unwrap();

    edit_form
        .query_descendants()
        .match_accessible_label("Cancel")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    assert!(
        sidebar
            .query_descendants()
            .match_type_name("EditBudgetTarget")
            .find_first()
            .is_none()
    );

    let category = category_state.get_categories().iter().next().unwrap();
    let target = category_state.invoke_get_budget_target(category.id);
    assert_eq!(target, Money::new(50).to_shared_string());
    Ok(())
}

#[test]
fn close_sidebar() -> Result<()> {
    let (app, _) = setup()?;
    let category_state: CategoryState = app.global();
    category_state.invoke_create_category_group(SharedString::new());
    let groups: Vec<_> = category_state.get_category_groups().iter().collect();
    category_state.invoke_create_category(SharedString::from("Rent"), groups[1].id.clone());

    ElementHandle::find_by_element_type_name(&app, "CategoryItem")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    create_budget_target(&app, Money::new(50));

    let sidebar = ElementHandle::find_by_element_type_name(&app, "SpendingPageSideBar")
        .next()
        .unwrap();

    sidebar
        .query_descendants()
        .match_accessible_label("Close")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    assert!(
        ElementHandle::find_by_element_type_name(&app, "SpendingPageSideBar")
            .next()
            .is_none()
    );
    Ok(())
}

#[test]
fn cancel_create_budget_target_form() -> Result<()> {
    let (app, _) = setup()?;
    let category_state: CategoryState = app.global();
    category_state.invoke_create_category_group(SharedString::new());
    let groups: Vec<_> = category_state.get_category_groups().iter().collect();
    category_state.invoke_create_category(SharedString::from("Rent"), groups[1].id.clone());

    let root_element = app.root_element();
    let category_item = root_element.find_by_type_name("CategoryItem");
    category_item.click();

    let sidebar = root_element.find_by_type_name("SpendingPageSideBar");
    sidebar.find_by_accessible_label("Create target").click();
    sidebar.find_by_accessible_label("Cancel").click();

    let sidebar = ElementHandle::find_by_element_type_name(&app, "SpendingPageSideBar")
        .next()
        .unwrap();

    assert!(
        sidebar
            .query_descendants()
            .match_type_name("CreateBudgetTarget")
            .find_first()
            .is_none()
    );

    let category = category_state.get_categories().iter().next().unwrap();
    assert!(!category_state.invoke_has_budget_target(category.id));
    Ok(())
}

#[test]
fn switch_after_creating_budget_target() -> Result<()> {
    let (app, _) = setup()?;
    let window = app.window();
    window.set_size(PhysicalSize::new(1200, 1200));

    let settings: Settings = app.global();
    settings.set_currency_code("CAD".to_shared_string());

    let category_state: CategoryState = app.global();
    category_state.invoke_create_category_group(SharedString::new());
    let groups: Vec<_> = category_state.get_category_groups().iter().collect();
    category_state.invoke_create_category(SharedString::from("Rent"), groups[1].id.clone());
    category_state
        .invoke_create_category(SharedString::from("Entertainment"), groups[1].id.clone());

    let category_items: Vec<_> =
        ElementHandle::find_by_element_type_name(&app, "CategoryItem").collect();

    category_items[0].mock_single_click(PointerEventButton::Left);

    create_budget_target(&app, Money::new(50));

    let category_items: Vec<_> =
        ElementHandle::find_by_element_type_name(&app, "CategoryItem").collect();

    category_items[1]
        .query_descendants()
        .match_type_name("TouchArea")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);
    let mut formatter = CurrencyFormatter::new();
    formatter.set_currency(Currency::CAD);

    let sidebar = ElementHandle::find_by_element_type_name(&app, "SpendingPageSideBar")
        .next()
        .unwrap();

    assert_exists(&sidebar, "Create target");
    let amount = formatter.format_money(Money::new(50))?;
    let zero_amount = formatter.format_money(Money::new(0))?;
    assert_not_exists(
        &sidebar,
        &format!("Assign {amount} more to reach your target."),
    );
    assert_not_exists(&sidebar, &format!("Assigned {zero_amount} of {amount}."));
    Ok(())
}

#[test]
fn budget_target_helper_text() -> Result<()> {
    let (app, _) = setup()?;
    let category_state: CategoryState = app.global();
    category_state.invoke_create_category_group(SharedString::new());
    let groups: Vec<_> = category_state.get_category_groups().iter().collect();
    category_state.invoke_create_category(SharedString::from("Rent"), groups[1].id.clone());

    ElementHandle::find_by_element_type_name(&app, "CategoryItem")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    create_budget_target(&app, Money::new(200));

    let sidebar = ElementHandle::find_by_element_type_name(&app, "SpendingPageSideBar")
        .next()
        .unwrap();

    let formatter = CurrencyFormatter::new();
    assert!(
        sidebar
            .query_descendants()
            .match_accessible_label(format!(
                "Assign {} more to reach your target.",
                formatter.format_money(Money::new(200)).unwrap()
            ))
            .find_first()
            .is_some()
    );
    assert!(
        sidebar
            .query_descendants()
            .match_accessible_label(format!(
                "Assigned {} of {}",
                formatter.format_money(Money::ZERO).unwrap(),
                formatter.format_money(Money::new(200)).unwrap()
            ))
            .find_first()
            .is_some()
    );

    let category = category_state.get_categories().iter().next().unwrap();
    let current_month = category_state.get_current_month();
    category_state.invoke_assign_money(
        category.id.clone(),
        Money::new(50).to_shared_string(),
        current_month.clone(),
    );

    assert!(
        sidebar
            .query_descendants()
            .match_accessible_label(format!(
                "Assign {} more to reach your target.",
                formatter.format_money(Money::new(150)).unwrap()
            ))
            .find_first()
            .is_some()
    );
    assert!(
        sidebar
            .query_descendants()
            .match_accessible_label(format!(
                "Assigned {} of {}",
                formatter.format_money(Money::new(50)).unwrap(),
                formatter.format_money(Money::new(200)).unwrap()
            ))
            .find_first()
            .is_some()
    );

    category_state.invoke_assign_money(
        category.id,
        Money::new(200).to_shared_string(),
        current_month,
    );
    assert!(
        sidebar
            .query_descendants()
            .match_accessible_label("You've reached your target.".to_string())
            .find_first()
            .is_some()
    );
    Ok(())
}

#[test]
fn assign_button_assigns_target_amount() -> Result<()> {
    let (app, _) = setup()?;
    let category_state: CategoryState = app.global();
    category_state.invoke_create_category_group(SharedString::new());
    let groups: Vec<_> = category_state.get_category_groups().iter().collect();
    category_state.invoke_create_category(SharedString::from("Rent"), groups[1].id.clone());

    let category = category_state.get_categories().iter().next().unwrap();
    category_state.invoke_set_budget_target(category.id.clone(), "200".to_shared_string());

    ElementHandle::find_by_element_type_name(&app, "CategoryItem")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    ElementHandle::find_by_accessible_label(&app, "Assign")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let budget = category_state.get_budgets().iter().next().unwrap();
    assert_eq!(budget.amount, Money::new(200).to_shared_string());
    Ok(())
}

#[test]
fn create_budget_target_form() -> Result<()> {
    let (app, _) = setup()?;
    let category_state: CategoryState = app.global();
    category_state.invoke_create_category_group(SharedString::new());
    let groups: Vec<_> = category_state.get_category_groups().iter().collect();
    category_state.invoke_create_category(SharedString::from("Rent"), groups[1].id.clone());

    ElementHandle::find_by_element_type_name(&app, "CategoryItem")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let helper_text =
        "A budget target is an estimate of how much you want to assign to a category each month.";

    assert!(
        ElementHandle::find_by_accessible_label(&app, helper_text)
            .next()
            .is_some()
    );

    create_budget_target(&app, Money::new(200));

    let category = category_state.get_categories().iter().next().unwrap();
    let target = category_state.invoke_get_budget_target(category.id);
    assert_eq!(target, Money::new(200).to_shared_string());

    assert!(
        ElementHandle::find_by_accessible_label(&app, helper_text)
            .next()
            .is_none()
    );
    Ok(())
}

#[test]
fn return_key_submits_target_form() -> Result<()> {
    let (app, _) = setup()?;
    let category_state: CategoryState = app.global();
    category_state.invoke_create_category_group(SharedString::new());
    let groups: Vec<_> = category_state.get_category_groups().iter().collect();
    category_state.invoke_create_category(SharedString::from("Rent"), groups[1].id.clone());

    ElementHandle::find_by_element_type_name(&app, "CategoryItem")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let helper_text =
        "A budget target is an estimate of how much you want to assign to a category each month.";

    assert!(
        ElementHandle::find_by_accessible_label(&app, helper_text)
            .next()
            .is_some()
    );

    ElementHandle::find_by_accessible_label(&app, "Create target")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    ElementHandle::find_by_element_type_name(&app, "TextField")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    i_slint_backend_testing::send_keyboard_string_sequence(&app, &SharedString::from("200"));
    i_slint_backend_testing::send_keyboard_string_sequence(&app, &SharedString::from(Key::Return));

    let category = category_state.get_categories().iter().next().unwrap();
    let target = category_state.invoke_get_budget_target(category.id);
    assert_eq!(target, Money::new(200).to_shared_string());

    assert!(
        ElementHandle::find_by_accessible_label(&app, helper_text)
            .next()
            .is_none()
    );
    Ok(())
}

#[test]
fn category_shown_in_sidebar() -> Result<()> {
    let (app, _) = setup()?;

    let category_state: CategoryState = app.global();
    category_state.invoke_create_category_group(SharedString::new());
    let groups: Vec<_> = category_state.get_category_groups().iter().collect();
    category_state.invoke_create_category(SharedString::from("Rent"), groups[1].id.clone());

    let sidebar = ElementHandle::find_by_element_type_name(&app, "SpendingPageSideBar").next();
    assert!(sidebar.is_none());

    ElementHandle::find_by_element_type_name(&app, "CategoryItem")
        .next()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let sidebar = ElementHandle::find_by_element_type_name(&app, "SpendingPageSideBar")
        .next()
        .unwrap();

    let title = sidebar
        .query_descendants()
        .match_type_name("Text")
        .match_accessible_label("Rent")
        .find_first();
    assert!(title.is_some());
    Ok(())
}

#[test]
fn assign_button_reloads_left_to_budget() -> Result<()> {
    let (app, service) = testing::setup()?;
    let settings: Settings = app.global();
    settings.set_currency_code("CAD".to_shared_string());

    let account = service.create_account("", AccountType::Cash)?;
    service
        .create_income()
        .amount(Money::new(750))
        .account(account.id)
        .submit()?;

    let category_state: CategoryState = app.global();
    category_state.invoke_create_category_group(SharedString::new());
    let groups: Vec<_> = category_state.get_category_groups().iter().collect();
    category_state.invoke_create_category(SharedString::from("Rent"), groups[1].id.clone());

    let root_element = app.root_element();
    root_element.find_by_accessible_label("Spending").click();

    let formatter = CurrencyFormatter::with_currency(Currency::CAD);

    let left_to_budget = root_element.find_by_id("SpendingPageBody::left-to-budget-amount");
    assert_eq!(
        left_to_budget.accessible_label().unwrap(),
        formatter.format_money(Money::new(750))?
    );

    root_element.find_by_type_name("CategoryItem").click();

    create_budget_target(&app, Money::new(500));

    let sidebar = root_element.find_by_type_name("SpendingPageSideBar");
    sidebar.find_by_accessible_label("Assign").click();
    assert_eq!(
        left_to_budget.accessible_label().unwrap(),
        formatter.format_money(Money::new(250))?
    );
    Ok(())
}

#[test]
fn category_helper_text() -> Result<()> {
    // TODO: test
    // - Budget progress

    i_slint_backend_testing::init_no_event_loop();
    let currency = Currency::CAD;
    let formatter = CurrencyFormatter::with_currency(currency);
    let run_test =
        |budgets: &[(Date, Money)], transactions: &[(Date, Money)], date: Date, text: &str| {
            let service = Service::open_in_memory().unwrap();
            service.create_account("", AccountType::Cash).unwrap();

            let group = service.create_category_group("").unwrap();
            let category = service.create_category("Test Category", group.id).unwrap();
            for (date, amount) in budgets {
                service
                    .create_budget(CreateBudgetOpts {
                        amount: Some(*amount),
                        month: Some(*date),
                        category_id: category.id,
                    })
                    .unwrap();
            }
            for (date, amount) in transactions {
                service
                    .create_expense()
                    .category(category.id)
                    .date(*date)
                    .amount(*amount)
                    .submit()
                    .unwrap();
            }

            let app = MainWindow::new().unwrap();
            let window = app.window();
            window.set_size(PhysicalSize::new(1200, 1200));
            let settings = SettingsStore::open_in_memory();
            controllers::bind_all(&app, &service, &settings).unwrap();
            let settings: Settings = app.global();
            settings.set_currency_code(currency.code().to_shared_string());
            let category_state: CategoryState = app.global();
            category_state.invoke_set_current_budget_month(date.into());

            let root_element = app.root_element();
            find_by_accessible_label(&root_element, "Spending")
                .mock_single_click(PointerEventButton::Left);
            let category_item = find_by_type_name(&root_element, "CategoryItem");
            let helper_text = category_item
                .query_descendants()
                .match_id("CategoryItem::helper-text")
                .find_first()
                .unwrap();
            assert_eq!(helper_text.accessible_label().unwrap(), text);
        };

    let now = ZonedDateTime::now().date();
    run_test(
        &[(now, Money::new(100))],
        &[(now, Money::new(100))],
        now,
        "Fully spent",
    );
    run_test(&[(now, Money::ZERO)], &[], now, "");
    // Rollover into future months
    run_test(
        &[(now, Money::new(100)), (now + 10.months(), Money::ZERO)],
        &[
            (now + 2.months(), Money::new(50)),
            (now + 7.months(), Money::new(50)),
        ],
        now + 10.months(),
        "Fully spent",
    );
    run_test(
        &[(now, Money::new(100)), (now - 2.months(), Money::ZERO)],
        &[
            (now + 2.months(), Money::new(50)),
            (now + 7.months(), Money::new(50)),
        ],
        now - 2.months(),
        "",
    );
    run_test(
        &[(now, Money::new(20))],
        &[(now, Money::new(50))],
        now,
        &format!("Overspent by {}", formatter.format_money(Money::new(30))?),
    );
    Ok(())
}

#[test]
fn category_left_to_spend() -> Result<()> {
    i_slint_backend_testing::init_no_event_loop();
    let currency = Currency::CAD;
    let formatter = CurrencyFormatter::with_currency(currency);
    let run_test =
        |budgets: &[(Date, Money)], transactions: &[(Date, Money)], date: Date, amount: Money| {
            let service = Service::open_in_memory().unwrap();
            service.create_account("", AccountType::Cash).unwrap();

            let group = service.create_category_group("").unwrap();
            let category = service.create_category("Test Category", group.id).unwrap();
            for (date, amount) in budgets {
                service
                    .create_budget(CreateBudgetOpts {
                        amount: Some(*amount),
                        month: Some(*date),
                        category_id: category.id,
                    })
                    .unwrap();
            }
            for (date, amount) in transactions {
                service
                    .create_expense()
                    .category(category.id)
                    .date(*date)
                    .amount(*amount)
                    .submit()
                    .unwrap();
            }

            let app = MainWindow::new().unwrap();
            let window = app.window();
            window.set_size(PhysicalSize::new(1200, 1200));
            let settings = SettingsStore::open_in_memory();
            controllers::bind_all(&app, &service, &settings).unwrap();
            let settings: Settings = app.global();
            settings.set_currency_code(currency.code().to_shared_string());
            let category_state: CategoryState = app.global();
            category_state.invoke_set_current_budget_month(date.into());

            let root_element = app.root_element();
            find_by_accessible_label(&root_element, "Spending")
                .mock_single_click(PointerEventButton::Left);
            let category_item = find_by_type_name(&root_element, "CategoryItem");
            let helper_text = category_item
                .query_descendants()
                .match_id("CategoryItem::left-to-spend")
                .find_first()
                .unwrap();
            assert_eq!(
                helper_text.accessible_label().unwrap(),
                formatter.format_money(amount).unwrap()
            );
        };

    let now = ZonedDateTime::now().date();
    run_test(
        &[(now, Money::new(100))],
        &[(now, Money::new(100))],
        now,
        Money::ZERO,
    );
    run_test(&[(now, Money::ZERO)], &[], now, Money::ZERO);
    // Rollover into future months
    run_test(
        &[(now, Money::new(100)), (now + 10.months(), Money::ZERO)],
        &[
            (now + 2.months(), Money::new(50)),
            (now + 7.months(), Money::new(25)),
        ],
        now + 10.months(),
        Money::new(25),
    );
    run_test(
        &[(now, Money::new(100)), (now - 2.months(), Money::ZERO)],
        &[
            (now + 2.months(), Money::new(50)),
            (now + 7.months(), Money::new(50)),
        ],
        now - 2.months(),
        Money::ZERO,
    );
    run_test(
        &[(now, Money::new(100)), (now - 2.months(), Money::ZERO)],
        &[
            (now + 2.months(), Money::new(30)),
            (now + 7.months(), Money::new(80)),
        ],
        now + 5.months(),
        Money::new(70),
    );
    run_test(
        &[(now, Money::new(20))],
        &[(now, Money::new(50))],
        now,
        Money::new(-30),
    );
    run_test(
        &[(now, Money::new(20))],
        &[(now, Money::new(10))],
        now,
        Money::new(10),
    );
    Ok(())
}

#[test]
fn category_progress_bar() -> Result<()> {
    i_slint_backend_testing::init_no_event_loop();
    let run_test =
        |budgets: &[(Date, Money)], transactions: &[(Date, Money)], date: Date, progress: f32| {
            let service = Service::open_in_memory().unwrap();
            service.create_account("", AccountType::Cash).unwrap();

            let group = service.create_category_group("").unwrap();
            let category = service.create_category("Test Category", group.id).unwrap();
            for (date, amount) in budgets {
                service
                    .create_budget(CreateBudgetOpts {
                        amount: Some(*amount),
                        month: Some(*date),
                        category_id: category.id,
                    })
                    .unwrap();
            }
            for (date, amount) in transactions {
                service
                    .create_expense()
                    .category(category.id)
                    .date(*date)
                    .amount(*amount)
                    .submit()
                    .unwrap();
            }

            let app = MainWindow::new().unwrap();
            let window = app.window();
            window.set_size(PhysicalSize::new(1200, 1200));
            let settings = SettingsStore::open_in_memory();
            controllers::bind_all(&app, &service, &settings).unwrap();
            let category_state: CategoryState = app.global();
            category_state.invoke_set_current_budget_month(date.into());

            let root_element = app.root_element();
            find_by_accessible_label(&root_element, "Spending")
                .mock_single_click(PointerEventButton::Left);
            let category_item = find_by_type_name(&root_element, "CategoryItem");
            let progress_bar = find_by_type_name(&category_item, "ProgressBar");
            assert_eq!(
                progress_bar.accessible_value().unwrap(),
                progress.to_shared_string()
            );
        };

    let now = ZonedDateTime::now().date();
    run_test(
        &[(now, Money::new(100))],
        &[(now, Money::new(100))],
        now,
        1.0,
    );
    run_test(&[(now, Money::ZERO)], &[], now, 0.0);
    // Rollover into future months
    run_test(
        &[(now, Money::new(100)), (now + 10.months(), Money::ZERO)],
        &[
            (now + 2.months(), Money::new(50)),
            (now + 7.months(), Money::new(25)),
        ],
        now + 10.months(),
        0.75,
    );
    run_test(
        &[(now, Money::new(100)), (now - 2.months(), Money::ZERO)],
        &[
            (now + 2.months(), Money::new(50)),
            (now + 7.months(), Money::new(50)),
        ],
        now - 2.months(),
        0.0,
    );
    run_test(
        &[(now, Money::new(100)), (now - 2.months(), Money::ZERO)],
        &[
            (now + 2.months(), Money::new(30)),
            (now + 7.months(), Money::new(80)),
        ],
        now + 5.months(),
        0.3,
    );
    run_test(
        &[(now, Money::new(100))],
        &[(now, Money::new(120))],
        now,
        1.2,
    );
    run_test(&[(now, Money::new(20))], &[(now, Money::new(10))], now, 0.5);
    Ok(())
}

#[test]
fn move_money() -> anyhow::Result<()> {
    let (app, mut service) = setup()?;
    service.create_account("", AccountType::Cash)?;
    service.create_income().amount(Money::new(100)).submit()?;
    let group = service.create_category_group("")?;
    let category1 = service.create_category("", group.id)?;
    let category2 = service.create_category("", group.id)?;

    service.assign_money(
        category1.id,
        Money::new(70),
        ZonedDateTime::now().date().year_month(),
    )?;
    let category_state: CategoryState = app.global();
    category_state.invoke_load_state();

    let root_element = app.root_element();
    root_element.find_by_accessible_label("Spending").click();
    root_element
        .find_by_accessible_id(&category1.id.to_string())
        .click();

    let quick_assign = root_element.find_by_type_name("QuickAssign");
    quick_assign.find_by_accessible_label("Move money").click();
    send_keyboard_string_sequence(&app, "20");
    quick_assign.find_by_type_name("ComboBox").click();
    quick_assign
        .find_by_accessible_value(&category2.id.to_string())
        .click();
    quick_assign.find_by_accessible_label("Confirm").click();
    let category1_budget = category_state.invoke_get_budget(
        category1.id.to_shared_string(),
        ZonedDateTime::now().date().into(),
    );
    let category2_budget = category_state.invoke_get_budget(
        category2.id.to_shared_string(),
        ZonedDateTime::now().date().into(),
    );
    assert_eq!(category1_budget.amount, Money::new(50).to_shared_string());
    assert_eq!(category2_budget.amount, Money::new(20).to_shared_string());

    anyhow::Ok(())
}

#[test]
fn category_breakdown() -> anyhow::Result<()> {
    let (app, mut service) = setup()?;
    service.create_account("", AccountType::Cash)?;
    service.create_income().amount(Money::new(500)).submit()?;
    let group = service.create_category_group("")?;
    let category = service.create_category("Groceries", group.id)?;

    let month = ZonedDateTime::now().date().year_month();
    service.assign_money(category.id, Money::new(10), month - 2.months())?;
    service.assign_money(category.id, Money::new(70), month - 1.month())?;
    service.assign_money(category.id, Money::new(100), month)?;

    service
        .create_expense()
        .category(category.id)
        .amount(Money::new(50))
        .date(month.into())
        .submit()?;

    let category_state: CategoryState = app.global();
    category_state.invoke_load_state();

    let root_element = app.root_element();
    root_element.find_by_accessible_label("Spending").click();
    root_element
        .find_by_accessible_id(&category.id.to_string())
        .click();

    let breakdown = root_element.find_by_type_name("Breakdown");

    assert_exists(&breakdown, "Available");
    assert_exists(&breakdown, "Left from previous months");
    assert_exists(&breakdown, "Assigned this month");

    let available = breakdown.find_by_id("Breakdown::available");
    let left_over = breakdown.find_by_id("Breakdown::left-over");
    let assigned_this_month = breakdown.find_by_id("Breakdown::assigned-this-month");

    let settings: Settings = app.global();
    settings.set_currency_code("CAD".to_shared_string());
    let formatter = CurrencyFormatter::with_currency(Currency::CAD);

    assert_eq!(
        available.accessible_label().unwrap(),
        formatter.format_money(Money::new(130))?
    );
    assert_eq!(
        left_over.accessible_label().unwrap(),
        formatter.format_money(Money::new(80))?
    );
    assert_eq!(
        assigned_this_month.accessible_label().unwrap(),
        formatter.format_money(Money::new(100))?
    );
    anyhow::Ok(())
}
