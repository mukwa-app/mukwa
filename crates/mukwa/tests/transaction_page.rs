// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use std::ops::ControlFlow;

use i_slint_backend_testing::{
    AccessibleRole, ElementHandle, ElementRoot, mock_elapsed_time, send_key_combo,
    send_keyboard_string_sequence,
};
use jiff::ZonedDateTime;
use mukwa::Result;
use mukwa::{
    testing::*,
    ui::{
        self, AccountState, CategoryState, CreateTransactionOpts, Settings, State, TransactionState,
    },
};
use mukwa_core::service::{CreateBudgetOpts, TransactionKind, TransactionType};
use mukwa_core::{Currency, Money, fmt::CurrencyFormatter, service::AccountType};
use slint::PhysicalSize;
use slint::{
    ComponentHandle, Model, SharedString, ToSharedString,
    platform::{Key, PointerEventButton},
};

#[test]
fn open_and_close_searchbox() -> Result<()> {
    let (app, _) = setup()?;

    let search = ElementHandle::find_by_element_type_name(&app, "Search")
        .next()
        .unwrap();

    assert!(
        search
            .query_descendants()
            .match_accessible_role(AccessibleRole::TextInput)
            .find_first()
            .is_none()
    );

    assert!(
        search
            .query_descendants()
            .match_accessible_label("Close")
            .find_first()
            .is_none()
    );

    search
        .query_descendants()
        .match_accessible_label("Search")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    mock_elapsed_time(1000);

    assert!(
        search
            .query_descendants()
            .match_accessible_role(AccessibleRole::TextInput)
            .find_first()
            .is_some()
    );

    search
        .query_descendants()
        .match_accessible_label("Clear")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    assert!(
        search
            .query_descendants()
            .match_type_name("TextField")
            .find_first()
            .is_none()
    );

    assert!(
        search
            .query_descendants()
            .match_accessible_label("Clear")
            .find_first()
            .is_none()
    );
    Ok(())
}

#[test]
fn type_in_searchbox() -> Result<()> {
    let (app, service) = setup()?;
    let transaction_state: TransactionState = app.global();
    service.create_account("", AccountType::Cash)?;
    service.create_expense().note("Burger").submit()?;
    service.create_expense().note("Burger king").submit()?;
    service.create_income().submit()?;
    transaction_state.invoke_load_transactions();

    let search = ElementHandle::find_by_element_type_name(&app, "Search")
        .next()
        .unwrap();

    search
        .query_descendants()
        .match_accessible_label("Search")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    mock_elapsed_time(1000);

    i_slint_backend_testing::send_keyboard_string_sequence(&app, "Burger");
    assert_eq!(transaction_state.get_transactions().iter().len(), 2);
    i_slint_backend_testing::send_keyboard_string_sequence(&app, " king");
    assert_eq!(transaction_state.get_transactions().iter().len(), 1);

    search
        .query_descendants()
        .match_accessible_label("Clear")
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);
    assert_eq!(transaction_state.get_transactions().iter().len(), 3);
    Ok(())
}

#[test]
fn total_balance_does_not_update_with_search() -> Result<()> {
    let (app, service) = setup()?;
    let transaction_state: TransactionState = app.global();
    let account_state: AccountState = app.global();
    let settings: Settings = app.global();
    settings.set_currency_code("USD".to_shared_string());
    service.create_account("", AccountType::Cash)?;
    service
        .create_income()
        .amount(Money::new(25))
        .note("Burger")
        .submit()?;
    service
        .create_income()
        .amount(Money::new(75))
        .note("Burger king")
        .submit()?;
    service.create_income().amount(Money::new(200)).submit()?;
    let root_element = app.root_element();
    transaction_state.invoke_load_transactions();
    account_state.invoke_load_accounts();

    let search = find_by_type_name(&root_element, "Search");
    find_by_accessible_label(&search, "Search").mock_single_click(PointerEventButton::Left);

    // Animation
    mock_elapsed_time(1000);

    let mut formatter = CurrencyFormatter::new();
    formatter.set_currency(Currency::USD);

    let root_element = app.root_element();
    let balance = find_by_id(&root_element, "TransactionPage::balance");

    i_slint_backend_testing::send_keyboard_string_sequence(&app, "Burger");
    assert_eq!(
        balance.accessible_label().unwrap(),
        formatter.format_money(Money::new(300))?
    );
    i_slint_backend_testing::send_keyboard_string_sequence(&app, " king");
    assert_eq!(
        balance.accessible_label().unwrap(),
        formatter.format_money(Money::new(300))?
    );

    find_by_accessible_label(&search, "Clear").mock_single_click(PointerEventButton::Left);
    assert_eq!(
        balance.accessible_label().unwrap(),
        formatter.format_money(Money::new(300))?
    );
    Ok(())
}

#[test]
fn account_balance_does_not_update_with_search() -> Result<()> {
    let (app, service) = setup()?;
    let account_state: AccountState = app.global();
    let transaction_state: TransactionState = app.global();
    let settings: Settings = app.global();

    settings.set_currency_code("USD".to_shared_string());
    account_state.invoke_create_account(
        "My account".to_shared_string(),
        ui::AccountType::Cash,
        "".to_shared_string(),
    );
    let accounts = service.fetch_accounts()?;
    let account = &accounts[0];
    service
        .create_income()
        .account(account.id)
        .amount(Money::new(25))
        .note("Burger")
        .submit()?;
    service
        .create_income()
        .account(account.id)
        .amount(Money::new(75))
        .note("Burger king")
        .submit()?;
    service
        .create_income()
        .account(account.id)
        .amount(Money::new(200))
        .submit()?;

    let root_element = app.root_element();
    account_state.invoke_load_accounts();
    transaction_state.invoke_load_transactions();

    find_by_accessible_label(&root_element, "My account")
        .mock_single_click(PointerEventButton::Left);

    let search = find_by_type_name(&root_element, "Search");
    find_by_accessible_label(&search, "Search").mock_single_click(PointerEventButton::Left);

    mock_elapsed_time(1000);

    let mut formatter = CurrencyFormatter::new();
    formatter.set_currency(Currency::USD);

    let balance = find_by_id(&root_element, "TransactionPage::balance");

    i_slint_backend_testing::send_keyboard_string_sequence(&app, "Burger");
    assert_eq!(
        balance.accessible_label().unwrap(),
        formatter.format_money(Money::new(300))?
    );
    i_slint_backend_testing::send_keyboard_string_sequence(&app, " king");
    assert_eq!(
        balance.accessible_label().unwrap(),
        formatter.format_money(Money::new(300))?
    );

    find_by_accessible_label(&search, "Clear").mock_single_click(PointerEventButton::Left);
    assert_eq!(
        balance.accessible_label().unwrap(),
        formatter.format_money(Money::new(300))?
    );
    Ok(())
}

#[test]
fn transactions_shown_in_table() -> Result<()> {
    let (app, service) = setup()?;
    let state = app.global::<State>();
    let transaction_state = app.global::<TransactionState>();
    let category_state = app.global::<CategoryState>();
    let settings = app.global::<Settings>();
    let account_state: AccountState = app.global();
    settings.invoke_set_currency_code("USD".to_shared_string());

    let group = service.create_category_group("")?;

    account_state.invoke_create_account(
        "Cash Account".to_shared_string(),
        ui::AccountType::Cash,
        "0".to_shared_string(),
    );

    category_state.invoke_create_category(
        "Entertainment".to_shared_string(),
        group.id.to_shared_string(),
    );

    let category = category_state.get_categories().iter().next().unwrap();

    transaction_state.invoke_create_transaction(CreateTransactionOpts {
        account_id: SharedString::new(),
        category_id: category.id,
        date: SharedString::from("2026-10-12"),
        note: SharedString::from("Note"),
        inflow: SharedString::new(),
        outflow: SharedString::from("500"),
        payee_id: SharedString::new(),
    });

    let transaction_table = ElementHandle::find_by_element_type_name(&app, "Table")
        .next()
        .unwrap();

    let rows = transaction_table
        .query_descendants()
        .match_type_name("TransactionRow")
        .find_all();
    assert_eq!(rows.len(), 1);

    let assert_has_text = |type_name: &str, text: &str| {
        let cell = rows[0]
            .query_descendants()
            .match_type_name(type_name)
            .find_first()
            .unwrap()
            .query_descendants()
            .match_type_name("Text")
            .find_first()
            .unwrap();

        assert_eq!(cell.accessible_label().unwrap(), SharedString::from(text));
    };

    let mut formatter = CurrencyFormatter::new();
    formatter.set_currency(Currency::USD);

    assert_has_text("CategoryCell", "Entertainment");
    assert_has_text("AccountCell", "Cash Account");
    assert_has_text("MoneyCell", &formatter.format_money(Money::new(500))?);
    assert_has_text("NoteCell", "Note");
    assert_has_text(
        "DateCell",
        &state.invoke_format_date(SharedString::from("2026-10-12")),
    );
    Ok(())
}

#[test]
fn negative_outflow_inverts_expense() -> anyhow::Result<()> {
    let (app, service) = setup()?;

    service.create_account("", AccountType::Cash)?;
    service.create_expense().amount(Money::new(50)).submit()?;
    let state: TransactionState = app.global();
    state.invoke_load_transactions();

    let root_element = app.root_element();
    root_element
        .find_by_type_name("TransactionRow")
        .find_by_id("TransactionRow::outflow-cell")
        .click();
    send_keyboard_string_sequence(&app, "-");
    send_key_combo(&app, [Key::Return]);

    let transactions = service.fetch_transactions()?;
    let transaction = &transactions[0];
    assert_eq!(transaction.amount, Money::new(50));
    assert_eq!(transaction.transaction_type(), TransactionType::Income);
    // TODO: test
    // - Transfers
    // - Starting balance
    // - Correction
    anyhow::Ok(())
}

#[test]
fn negative_inflow_inverts_income() -> anyhow::Result<()> {
    let (app, service) = setup()?;
    let window = app.window();
    // Slightly hacky because the table cell widths are messed up
    window.set_size(PhysicalSize::new(2200, 1200));

    service.create_account("", AccountType::Cash)?;
    service.create_income().amount(Money::new(50)).submit()?;
    let state: TransactionState = app.global();
    state.invoke_load_transactions();

    let root_element = app.root_element();
    root_element
        .find_by_type_name("TransactionRow")
        .find_by_id("TransactionRow::inflow-cell")
        .click();
    send_keyboard_string_sequence(&app, "-");
    send_key_combo(&app, [Key::Return]);

    let transactions = service.fetch_transactions()?;
    let transaction = &transactions[0];
    assert_eq!(transaction.amount, Money::new(50));
    assert_eq!(transaction.transaction_type(), TransactionType::Expense);
    anyhow::Ok(())
}

#[test]
fn create_simple_transaction() -> Result<()> {
    let (app, _) = setup()?;
    let transaction_state = app.global::<TransactionState>();
    let account_state: AccountState = app.global();
    account_state.invoke_create_account(
        "Cash Account".to_shared_string(),
        ui::AccountType::Cash,
        "0".to_shared_string(),
    );

    let new_transaction_row =
        ElementHandle::find_by_element_type_name(&app, "NewTransactionRow").next();
    assert!(new_transaction_row.is_none());

    let button = ElementHandle::find_by_accessible_label(&app, "New")
        .next()
        .unwrap();

    button.mock_single_click(PointerEventButton::Left);

    let new_transaction_row = ElementHandle::find_by_element_type_name(&app, "NewTransactionRow")
        .next()
        .unwrap();

    new_transaction_row
        .query_descendants()
        .match_predicate(|element| element.accessible_label() == Some(SharedString::from("Save")))
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let account = account_state.get_accounts().iter().next().unwrap();
    let transactions: Vec<_> = transaction_state.get_transactions().iter().collect();
    assert_eq!(transactions.len(), 1);
    assert_eq!(
        transactions[0].date,
        ZonedDateTime::now().date().to_shared_string()
    );
    assert_eq!(transactions[0].amount, Money::ZERO.to_shared_string());
    assert_eq!(transactions[0].account_id, account.id);
    assert!(transactions[0].category_id.is_empty());
    assert!(transactions[0].payee_id.is_empty());
    assert!(transactions[0].note.is_empty());

    assert!(
        ElementHandle::find_by_element_type_name(&app, "NewTransactionRow")
            .next()
            .is_none()
    );

    button.mock_single_click(PointerEventButton::Left);
    let new_transaction_row = ElementHandle::find_by_element_type_name(&app, "NewTransactionRow")
        .next()
        .unwrap();
    new_transaction_row
        .query_descendants()
        .match_predicate(|element| {
            element.accessible_label() == Some(SharedString::from("Save and add another"))
        })
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let transactions: Vec<_> = transaction_state.get_transactions().iter().collect();
    assert_eq!(transactions.len(), 2);

    assert!(
        ElementHandle::find_by_element_type_name(&app, "NewTransactionRow")
            .next()
            .is_some()
    );
    Ok(())
}

#[test]
fn new_transaction_row_payee_text() -> Result<()> {
    let (app, service) = setup()?;
    let account_state: AccountState = app.global();
    let category_state = app.global::<CategoryState>();
    account_state.invoke_create_account(
        "Cash Account".to_shared_string(),
        ui::AccountType::Cash,
        "0".to_shared_string(),
    );

    let group = service.create_category_group("")?;
    category_state.invoke_create_category(
        "Entertainment".to_shared_string(),
        group.id.to_shared_string(),
    );
    category_state
        .invoke_create_category("Groceries".to_shared_string(), group.id.to_shared_string());

    let button = ElementHandle::find_by_accessible_label(&app, "New")
        .next()
        .unwrap();
    button.mock_single_click(PointerEventButton::Left);

    let new_transaction_row = ElementHandle::find_by_element_type_name(&app, "NewTransactionRow")
        .next()
        .unwrap();

    let payee_text = new_transaction_row
        .query_descendants()
        .match_type_name("PayeeCell")
        .find_first()
        .unwrap()
        .query_descendants()
        .match_type_name("Text")
        .find_first()
        .unwrap();

    assert!(payee_text.accessible_label().unwrap().is_empty());

    let category_cell = new_transaction_row
        .query_descendants()
        .match_type_name("CategoryCell")
        .find_first()
        .unwrap();

    let categories: Vec<_> = category_state.get_categories().iter().collect();

    category_cell.mock_single_click(PointerEventButton::Left);
    category_cell.visit_descendants(|element| {
        if let Some(value) = element.accessible_value()
            && value == categories[1].id
        {
            element.mock_single_click(PointerEventButton::Left);
            return ControlFlow::Break(element);
        }
        ControlFlow::<ElementHandle>::Continue(())
    });

    assert!(payee_text.accessible_label().unwrap().is_empty());
    Ok(())
}

#[test]
fn new_transaction_row_category_text() -> Result<()> {
    let (app, service) = setup()?;
    let account_state: AccountState = app.global();

    let category_state = app.global::<CategoryState>();
    account_state.invoke_create_account(
        "Cash Account".to_shared_string(),
        ui::AccountType::Cash,
        "0".to_shared_string(),
    );

    let group = service.create_category_group("")?;
    category_state.invoke_create_category(
        "Entertainment".to_shared_string(),
        group.id.to_shared_string(),
    );
    category_state
        .invoke_create_category("Groceries".to_shared_string(), group.id.to_shared_string());

    let button = ElementHandle::find_by_accessible_label(&app, "New")
        .next()
        .unwrap();
    button.mock_single_click(PointerEventButton::Left);

    let new_transaction_row = ElementHandle::find_by_element_type_name(&app, "NewTransactionRow")
        .next()
        .unwrap();

    let category_text = new_transaction_row
        .query_descendants()
        .match_type_name("CategoryCell")
        .find_first()
        .unwrap()
        .query_descendants()
        .match_type_name("Text")
        .find_first()
        .unwrap();

    assert!(category_text.accessible_label().unwrap().is_empty());

    let categories: Vec<_> = category_state.get_categories().iter().collect();

    let category_cell = new_transaction_row.find_by_type_name("CategoryCell");
    category_cell.mock_single_click(PointerEventButton::Left);
    category_cell.visit_descendants(|element| {
        if let Some(value) = element.accessible_value()
            && value == categories[1].id
        {
            element.mock_single_click(PointerEventButton::Left);
            return ControlFlow::Break(element);
        }
        ControlFlow::<ElementHandle>::Continue(())
    });

    let category_text = new_transaction_row
        .query_descendants()
        .match_type_name("CategoryCell")
        .find_first()
        .unwrap()
        .query_descendants()
        .match_type_name("Text")
        .find_first()
        .unwrap();
    assert_eq!(category_text.accessible_label().unwrap(), "Groceries");
    Ok(())
}

#[test]
fn new_transaction_row_select_account() -> Result<()> {
    let (app, _) = setup()?;
    let account_state: AccountState = app.global();
    let transaction_state = app.global::<TransactionState>();
    account_state.invoke_create_account(
        "Cash Account".to_shared_string(),
        ui::AccountType::Cash,
        "0".to_shared_string(),
    );
    account_state.invoke_create_account(
        "Credit Account".to_shared_string(),
        ui::AccountType::Credit,
        "0".to_shared_string(),
    );

    let button = ElementHandle::find_by_accessible_label(&app, "New")
        .next()
        .unwrap();
    button.mock_single_click(PointerEventButton::Left);

    let new_transaction_row = ElementHandle::find_by_element_type_name(&app, "NewTransactionRow")
        .next()
        .unwrap();

    let account_text = new_transaction_row
        .query_descendants()
        .match_type_name("AccountCell")
        .find_first()
        .unwrap()
        .query_descendants()
        .match_type_name("Text")
        .find_first()
        .unwrap();

    assert_eq!(account_text.accessible_label().unwrap(), "Cash Account");

    let account_cell = new_transaction_row
        .query_descendants()
        .match_type_name("AccountCell")
        .find_first()
        .unwrap();

    let accounts: Vec<_> = account_state.get_accounts().iter().collect();
    account_cell.mock_single_click(PointerEventButton::Left);
    account_cell.visit_descendants(|element| {
        if let Some(value) = element.accessible_value()
            && value == accounts[1].id
        {
            element.mock_single_click(PointerEventButton::Left);
            return ControlFlow::Break(element);
        }
        ControlFlow::<ElementHandle>::Continue(())
    });

    let account_cell = new_transaction_row
        .query_descendants()
        .match_type_name("AccountCell")
        .find_first()
        .unwrap()
        .query_descendants()
        .match_type_name("Text")
        .find_first()
        .unwrap();
    assert_eq!(account_cell.accessible_label().unwrap(), "Credit Account");

    new_transaction_row
        .query_descendants()
        .match_predicate(|element| element.accessible_label() == Some(SharedString::from("Save")))
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let accounts: Vec<_> = account_state.get_accounts().iter().collect();
    let transactions: Vec<_> = transaction_state.get_transactions().iter().collect();
    assert_eq!(transactions.len(), 1);
    assert_eq!(transactions[0].account_id, accounts[1].id);
    Ok(())
}

#[test]
fn cancel_new_transaction_row() -> Result<()> {
    let (app, _) = setup()?;

    let new_transaction_row =
        ElementHandle::find_by_element_type_name(&app, "NewTransactionRow").next();
    assert!(new_transaction_row.is_none());

    let button = ElementHandle::find_by_accessible_label(&app, "New")
        .next()
        .unwrap();

    button.mock_single_click(PointerEventButton::Left);

    let new_transaction_row = ElementHandle::find_by_element_type_name(&app, "NewTransactionRow")
        .next()
        .unwrap();

    new_transaction_row
        .query_descendants()
        .match_predicate(|element| element.accessible_label() == Some(SharedString::from("Cancel")))
        .find_first()
        .unwrap()
        .mock_single_click(PointerEventButton::Left);

    let new_transaction_row =
        ElementHandle::find_by_element_type_name(&app, "NewTransactionRow").next();
    assert!(new_transaction_row.is_none());
    Ok(())
}

#[test]
fn create_transaction_updates_account_balance() -> crate::Result<()> {
    let (app, _) = setup()?;
    let account_state: AccountState = app.global();
    app.global::<Settings>()
        .set_currency_code("CAD".to_shared_string());
    let formatter = CurrencyFormatter::with_currency(Currency::CAD);
    let root_element = app.root_element();

    account_state.invoke_create_account(
        "My account".to_shared_string(),
        ui::AccountType::Cash,
        "".to_shared_string(),
    );

    let page = find_by_type_name(&root_element, "TransactionPage");
    let create_transaction = |text: &str| {
        find_by_accessible_label(&page, "New").mock_single_click(PointerEventButton::Left);
        find_by_id(&page, "NewTransactionRow::outflow-cell")
            .mock_single_click(PointerEventButton::Left);
        // Clear the text field
        i_slint_backend_testing::send_key_combo(
            &app,
            [
                Key::RightArrow,
                Key::RightArrow,
                Key::RightArrow,
                Key::RightArrow,
                Key::RightArrow,
                Key::Backspace,
                Key::Backspace,
                Key::Backspace,
                Key::Backspace,
                Key::Backspace,
            ],
        );
        i_slint_backend_testing::send_keyboard_string_sequence(&app, text);
        i_slint_backend_testing::send_keyboard_string_sequence(
            &app,
            &SharedString::from(Key::Return),
        );
        find_by_accessible_label(&page, "Save").mock_single_click(PointerEventButton::Left);
    };

    create_transaction("10");
    assert_eq!(
        find_by_id(&root_element, "AccountListItem::balance")
            .accessible_label()
            .unwrap(),
        formatter.format_money(Money::new(-10))?
    );
    assert_eq!(
        find_by_id(&root_element, "TransactionPage::balance")
            .accessible_label()
            .unwrap(),
        formatter.format_money(Money::new(-10))?
    );

    find_by_type_name(&root_element, "AccountListItem").mock_single_click(PointerEventButton::Left);
    create_transaction("50");

    assert_eq!(
        find_by_id(&root_element, "TransactionPage::balance")
            .accessible_label()
            .unwrap(),
        formatter.format_money(Money::new(-60))?
    );
    Ok(())
}

#[test]
fn delete_transaction_updates_account_balance() -> crate::Result<()> {
    let (app, _) = setup()?;
    let account_state: AccountState = app.global();
    app.global::<Settings>()
        .set_currency_code("CAD".to_shared_string());
    let formatter = CurrencyFormatter::with_currency(Currency::CAD);
    let root_element = app.root_element();

    account_state.invoke_create_account(
        "My account".to_shared_string(),
        ui::AccountType::Cash,
        "".to_shared_string(),
    );

    let page = find_by_type_name(&root_element, "TransactionPage");
    let create_transaction = |text: &str| {
        find_by_accessible_label(&page, "New").mock_single_click(PointerEventButton::Left);
        find_by_id(&page, "NewTransactionRow::outflow-cell")
            .mock_single_click(PointerEventButton::Left);
        // Clear the text field
        i_slint_backend_testing::send_key_combo(
            &app,
            [
                Key::RightArrow,
                Key::RightArrow,
                Key::RightArrow,
                Key::RightArrow,
                Key::RightArrow,
                Key::Backspace,
                Key::Backspace,
                Key::Backspace,
                Key::Backspace,
                Key::Backspace,
            ],
        );
        i_slint_backend_testing::send_keyboard_string_sequence(&app, text);
        i_slint_backend_testing::send_keyboard_string_sequence(
            &app,
            &SharedString::from(Key::Return),
        );
        find_by_accessible_label(&page, "Save").mock_single_click(PointerEventButton::Left);
    };

    create_transaction("10");
    create_transaction("40");
    create_transaction("60");

    let transactions = find_all_by_type_name(&page, "TransactionRow");
    find_by_type_name(&transactions[2], "Checkbox").mock_single_click(PointerEventButton::Left);
    find_by_accessible_label(&page, "Delete").mock_single_click(PointerEventButton::Left);
    assert_eq!(
        find_by_id(&root_element, "AccountListItem::balance")
            .accessible_label()
            .unwrap(),
        formatter.format_money(Money::new(-100))?
    );
    assert_eq!(
        find_by_id(&root_element, "TransactionPage::balance")
            .accessible_label()
            .unwrap(),
        formatter.format_money(Money::new(-100))?
    );

    find_by_type_name(&root_element, "AccountListItem").mock_single_click(PointerEventButton::Left);
    let transactions = find_all_by_type_name(&page, "TransactionRow");
    find_by_type_name(&transactions[0], "Checkbox").mock_single_click(PointerEventButton::Left);
    find_by_accessible_label(&page, "Delete").mock_single_click(PointerEventButton::Left);

    assert_eq!(
        find_by_id(&root_element, "TransactionPage::balance")
            .accessible_label()
            .unwrap(),
        formatter.format_money(Money::new(-40))?
    );
    Ok(())
}

#[test]
fn edit_outflow_updates_account_balance() -> crate::Result<()> {
    let (app, service) = setup()?;
    let account_state: AccountState = app.global();
    let transaction_state: TransactionState = app.global();
    app.global::<Settings>()
        .set_currency_code("CAD".to_shared_string());
    let formatter = CurrencyFormatter::with_currency(Currency::CAD);
    let root_element = app.root_element();

    account_state.invoke_create_account(
        "My account".to_shared_string(),
        ui::AccountType::Cash,
        "".to_shared_string(),
    );

    service.create_expense().amount(Money::new(20)).submit()?;
    transaction_state.invoke_load_transactions();
    account_state.invoke_load_accounts();

    let edit_transaction = |text: &str| {
        find_by_id(&root_element, "TransactionRow::outflow-cell")
            .mock_single_click(PointerEventButton::Left);
        // Clear the text field
        i_slint_backend_testing::send_key_combo(
            &app,
            [
                Key::RightArrow,
                Key::RightArrow,
                Key::RightArrow,
                Key::RightArrow,
                Key::RightArrow,
                Key::Backspace,
                Key::Backspace,
                Key::Backspace,
                Key::Backspace,
                Key::Backspace,
            ],
        );
        i_slint_backend_testing::send_keyboard_string_sequence(&app, text);
        i_slint_backend_testing::send_keyboard_string_sequence(
            &app,
            &SharedString::from(Key::Return),
        );
    };

    edit_transaction("10");
    assert_eq!(
        find_by_id(&root_element, "TransactionPage::balance")
            .accessible_label()
            .unwrap(),
        formatter.format_money(Money::new(-10))?
    );
    assert_eq!(
        find_by_id(&root_element, "AccountListItem::balance")
            .accessible_label()
            .unwrap(),
        formatter.format_money(Money::new(-10))?
    );

    find_by_type_name(&root_element, "AccountListItem").mock_single_click(PointerEventButton::Left);
    edit_transaction("50");

    assert_eq!(
        find_by_id(&root_element, "TransactionPage::balance")
            .accessible_label()
            .unwrap(),
        formatter.format_money(Money::new(-50))?
    );
    Ok(())
}

#[test]
fn audit_account_button_visibility() -> Result<()> {
    let (app, _) = setup()?;
    let root_element = app.root_element();
    let account_state: AccountState = app.global();
    account_state.invoke_create_account(
        "My account".to_shared_string(),
        ui::AccountType::Cash,
        "".to_shared_string(),
    );

    assert!(
        root_element
            .query_descendants()
            .match_accessible_role(AccessibleRole::Button)
            .match_accessible_label("Audit")
            .find_first()
            .is_none()
    );

    find_by_accessible_label(&root_element, "My account")
        .mock_single_click(PointerEventButton::Left);

    assert!(
        root_element
            .query_descendants()
            .match_accessible_role(AccessibleRole::Button)
            .match_accessible_label("Audit")
            .find_first()
            .is_some()
    );

    Ok(())
}

#[test]
fn view_all_transactions_button_visibility() -> Result<()> {
    let (app, service) = setup()?;
    let account = service.create_account("Cash", AccountType::Cash)?;
    service.create_account("Credit card", AccountType::Credit)?;
    service.create_expense().amount(Money::new(50)).submit()?;
    service.create_correction_transaction(account.id, Money::new(100))?;
    service.audit_account(account.id)?;

    let transaction_state: TransactionState = app.global();
    let account_state: AccountState = app.global();
    transaction_state.invoke_load_transactions();
    account_state.invoke_load_accounts();

    let root_element = app.root_element();

    let assert_visible = |visible: bool| {
        assert_eq!(
            root_element
                .query_descendants()
                .match_accessible_label("Audited transactions are hidden")
                .find_first()
                .is_some(),
            visible
        );
        assert_eq!(
            root_element
                .query_descendants()
                .match_accessible_label("View all transactions")
                .find_first()
                .is_some(),
            visible
        );
    };

    let sidebar = root_element.find_by_type_name("Sidebar");
    sidebar.find_by_accessible_label("All accounts").click();
    assert_visible(true);
    sidebar.find_by_accessible_label("Cash").click();
    assert_visible(true);
    sidebar.find_by_accessible_label("Credit card").click();
    assert_visible(false);
    Ok(())
}

#[test]
fn view_audited_transactions() -> Result<()> {
    let (app, service) = setup()?;
    let account = service.create_account("", AccountType::Cash)?;
    service.create_expense().amount(Money::new(50)).submit()?;
    service.create_correction_transaction(account.id, Money::new(100))?;
    service.audit_account(account.id)?;

    let transaction_state: TransactionState = app.global();
    transaction_state.invoke_load_transactions();

    let root_element = app.root_element();
    assert!(
        root_element
            .find_all_by_type_name("TransactionRow")
            .is_empty()
    );

    root_element
        .find_by_accessible_label("View all transactions")
        .click();
    assert_eq!(
        root_element.find_all_by_type_name("TransactionRow").len(),
        2
    );
    Ok(())
}

#[test]
fn audit_account_with_matching_balance() -> Result<()> {
    let (app, service) = setup()?;
    let settings: Settings = app.global();
    settings.set_currency_code("CAD".to_shared_string());

    let root_element = app.root_element();
    let account_state: AccountState = app.global();
    account_state.invoke_create_account(
        "My account".to_shared_string(),
        ui::AccountType::Cash,
        "".to_shared_string(),
    );
    service.create_expense().amount(Money::new(50)).submit()?;
    account_state.invoke_load_accounts();

    find_by_accessible_label(&root_element, "My account")
        .mock_single_click(PointerEventButton::Left);
    find_by_accessible_label(&root_element, "Audit").mock_single_click(PointerEventButton::Left);

    let audit_element = find_by_type_name(&root_element, "Audit");
    assert!(
        audit_element
            .query_descendants()
            .match_accessible_label("Is your bank account balance:")
            .find_first()
            .is_some()
    );

    let formatter = CurrencyFormatter::with_currency(Currency::CAD);
    let balance = formatter.format_money(Money::new(-50))?;
    assert!(
        audit_element
            .query_descendants()
            .match_accessible_label(balance)
            .find_first()
            .is_some()
    );

    find_by_accessible_label(&audit_element, "Yes").mock_single_click(PointerEventButton::Left);
    let transactions = service.fetch_transactions()?;
    assert!(transactions[0].audited);
    Ok(())
}

#[test]
fn hide_audited_transactions() -> Result<()> {
    let (app, service) = setup()?;
    let account = service.create_account("", AccountType::Cash)?;
    let account2 = service.create_account("", AccountType::Cash)?;
    service.create_expense().account(account.id).submit()?;
    service.create_income().account(account.id).submit()?;
    service.create_expense().account(account2.id).submit()?;

    let transaction_state: TransactionState = app.global();
    transaction_state.invoke_load_transactions();

    let root_element = app.root_element();
    let table = find_by_type_name(&root_element, "TransactionTable");
    let transactions = find_all_by_type_name(&root_element, "TransactionRow");
    assert_eq!(transactions.len(), 3);
    transaction_state.invoke_audit_account(account.id.to_shared_string());
    transaction_state.invoke_load_transactions();

    let transactions = table
        .query_descendants()
        .match_type_name("TransactionRow")
        .find_all();
    assert_eq!(transactions.len(), 1);
    Ok(())
}

#[test]
fn unlock_transaction() -> Result<()> {
    let (app, service) = setup()?;

    let transaction_state: TransactionState = app.global();
    let account_state: AccountState = app.global();
    let credit = service.create_account("Credit card", AccountType::Credit)?;

    service.create_expense().account(credit.id).submit()?;
    service.audit_account(credit.id)?;
    service.create_expense().account(credit.id).submit()?;

    transaction_state.invoke_load_transactions();
    account_state.invoke_load_accounts();

    let root_element = app.root_element();
    root_element.find_by_accessible_label("Credit card").click();
    root_element.find_by_type_name("Checkbox").click();

    assert_eq!(
        root_element.find_all_by_type_name("TransactionRow").len(),
        1
    );
    root_element.find_by_accessible_label("Unlock").click();
    assert_eq!(
        root_element.find_all_by_type_name("TransactionRow").len(),
        2
    );

    for t in transaction_state.get_all_transactions().iter() {
        assert!(!t.audited);
    }
    Ok(())
}

#[test]
fn unlock_button_visibility() -> Result<()> {
    let (app, service) = setup()?;

    let transaction_state: TransactionState = app.global();
    let account_state: AccountState = app.global();
    let cash = service.create_account("Cash", AccountType::Cash)?;
    let credit = service.create_account("Credit card", AccountType::Credit)?;

    service.create_expense().account(credit.id).submit()?;
    service.audit_account(credit.id)?;
    service.create_expense().account(credit.id).submit()?;
    service.create_expense().account(cash.id).submit()?;

    transaction_state.invoke_load_transactions();
    account_state.invoke_load_accounts();

    let root_element = app.root_element();
    root_element.find_by_accessible_label("Cash").click();
    root_element.find_by_type_name("Checkbox").click();

    assert!(
        root_element
            .query_descendants()
            .match_accessible_label("Unlock")
            .find_first()
            .is_none(),
    );
    root_element.find_by_type_name("Checkbox").click();
    root_element.find_by_accessible_label("Credit card").click();
    root_element.find_by_type_name("Checkbox").click();
    assert!(
        root_element
            .query_descendants()
            .match_accessible_label("Unlock")
            .find_first()
            .is_some(),
    );
    root_element.find_by_type_name("Checkbox").click();
    assert!(
        root_element
            .query_descendants()
            .match_accessible_label("Unlock")
            .find_first()
            .is_none(),
    );
    Ok(())
}

#[test]
fn audit_account_create_correction() -> Result<()> {
    let (app, service) = setup()?;
    let settings: Settings = app.global();
    settings.set_currency_code("CAD".to_shared_string());

    let root_element = app.root_element();
    let account_state: AccountState = app.global();
    let transaction_state: TransactionState = app.global();
    let account = service.create_account("My account", AccountType::Cash)?;
    service
        .create_expense()
        .account(account.id)
        .amount(Money::new(50))
        .submit()?;
    transaction_state.invoke_load_transactions();
    account_state.invoke_load_accounts();
    root_element.find_by_accessible_label("My account").click();
    root_element.find_by_accessible_label("Audit").click();

    let audit_element = root_element.find_by_type_name("Audit");
    assert!(
        audit_element
            .query_descendants()
            .match_accessible_label("Is your bank account balance:")
            .find_first()
            .is_some()
    );

    let formatter = CurrencyFormatter::with_currency(Currency::CAD);
    audit_element.find_by_accessible_label("No").click();

    assert!(
        audit_element
            .query_descendants()
            .match_accessible_label("Enter your account balance")
            .find_first()
            .is_some()
    );

    let text_field = find_by_type_name(&audit_element, "TextInput");
    send_keyboard_string_sequence(&app, "not a decimal");
    assert_eq!(text_field.accessible_value().unwrap(), "");
    send_keyboard_string_sequence(&app, "25");
    assert_eq!(text_field.accessible_value().unwrap(), "25");
    find_by_accessible_label(&audit_element, "Continue")
        .mock_single_click(PointerEventButton::Left);

    let difference = formatter.format_money(Money::new(75))?;
    assert_eq!(
        find_by_id(&audit_element, "Audit::balance-difference")
            .accessible_label()
            .unwrap(),
        difference,
    );
    assert!(
        audit_element
            .query_descendants()
            .match_accessible_label("Difference")
            .find_first()
            .is_some()
    );

    audit_element
        .find_by_accessible_label("Create adjustment and finish")
        .click();

    let mut transactions = service.fetch_transactions()?;
    transactions.sort_by(|a, b| a.id.cmp(&b.id).reverse());
    transactions.iter().for_each(|t| assert!(t.audited));
    assert_eq!(transactions[0].amount, Money::new(75));
    assert_eq!(transactions[0].kind, TransactionKind::Correction);
    assert_eq!(
        root_element
            .find_by_id("TransactionPage::balance")
            .accessible_label()
            .unwrap(),
        formatter.format_money(Money::new(25))?
    );
    Ok(())
}

#[test]
fn delete_transaction_keyboard_shortcuts() -> Result<()> {
    let (app, service) = setup()?;
    let settings: Settings = app.global();
    settings.set_currency_code("CAD".to_shared_string());

    let root_element = app.root_element();
    let transaction_state: TransactionState = app.global();

    service.create_account("", AccountType::Cash)?;
    let t1 = service.create_expense().submit()?;
    let t2 = service.create_expense().submit()?;
    service.create_expense().submit()?;
    service.create_expense().submit()?;

    transaction_state.invoke_load_transactions();

    root_element
        .find_by_accessible_id(&t1.id.to_string())
        .find_by_type_name("Checkbox")
        .click();
    i_slint_backend_testing::send_key_combo(&app, [Key::Delete]);

    let ids: Vec<_> = transaction_state
        .get_all_transactions()
        .iter()
        .map(|t| t.id)
        .collect();
    assert_eq!(ids.len(), 3);
    assert!(!ids.contains(&t1.id.to_shared_string()));

    root_element
        .find_by_accessible_id(&t2.id.to_string())
        .find_by_type_name("Checkbox")
        .click();
    i_slint_backend_testing::send_key_combo(&app, [Key::Backspace]);

    let ids: Vec<_> = transaction_state
        .get_all_transactions()
        .iter()
        .map(|t| t.id)
        .collect();
    assert!(!ids.contains(&t2.id.to_shared_string()));
    assert_eq!(ids.len(), 2);

    root_element.find_by_type_name("Checkbox").click();
    i_slint_backend_testing::send_key_combo(&app, [Key::Backspace]);
    let ids: Vec<_> = transaction_state
        .get_all_transactions()
        .iter()
        .map(|t| t.id)
        .collect();
    assert!(ids.is_empty());
    Ok(())
}

#[test]
fn category_cell_combobox_shows_available_to_spend() -> Result<()> {
    let (app, service) = setup()?;
    service.create_account("", AccountType::Cash)?;
    let group = service.create_category_group("")?;
    let category = service.create_category("Rent", group.id)?;
    service.create_budget(CreateBudgetOpts {
        amount: Some(Money::new(100)),
        category_id: category.id,
        ..Default::default()
    })?;

    service.create_expense().amount(Money::new(50)).submit()?;

    let transaction_state: TransactionState = app.global();
    let category_state: CategoryState = app.global();
    transaction_state.invoke_load_transactions();
    category_state.invoke_load_state();

    let settings: Settings = app.global();
    settings.set_currency_code("GBP".to_shared_string());

    let root_element = app.root_element();
    let transaction_row = root_element.find_by_type_name("TransactionRow");

    let category_cell = transaction_row.find_by_type_name("CategoryCell");
    category_cell.click();
    let list_item = category_cell.find_by_type_name("ComboBoxListItem");
    let labels = list_item.find_all_by_type_name("Text");

    let formatter = CurrencyFormatter::with_currency(Currency::GBP);
    let available = service.available_to_spend(category.id, ZonedDateTime::now().date())?;
    assert_eq!(labels[0].accessible_label().unwrap(), "Rent");
    assert_eq!(
        labels[1].accessible_label().unwrap(),
        formatter.format_money(available)?
    );
    Ok(())
}
