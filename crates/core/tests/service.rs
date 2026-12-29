// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use jiff::civil::{Date, date};
use jiff::{ToSpan, ZonedDateTime};
use mukwa_core::migrator::Migrator;
use mukwa_core::service::{
    AccountType, Category, CategoryKind, CreateBudgetOpts, GroupKind, Service, TransactionKind,
    TransactionType,
};
use mukwa_core::{DateExt, Result};
use mukwa_core::{Money, create_test_db};
use rstest::rstest;
use rusqlite::{Connection, OptionalExtension};
use uuid::Uuid;

#[test]
fn assign_money() -> crate::Result<()> {
    let mut service = Service::open_in_memory()?;
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;

    let date = ZonedDateTime::now().date();
    service.assign_money(category.id, Money::new(50), date.year_month())?;
    let budgets = service.fetch_budgets()?;
    assert_eq!(budgets.len(), 1);
    assert_eq!(budgets[0].amount, Money::new(50));
    assert_eq!(budgets[0].year, date.year() as i64);
    assert_eq!(budgets[0].month, date.month() as i64);
    assert_eq!(budgets[0].category_id, category.id);

    service.assign_money(category.id, Money::new(500), date.year_month())?;
    let budgets = service.fetch_budgets()?;
    assert_eq!(budgets.len(), 1);
    assert_eq!(budgets[0].amount, Money::new(500));
    Ok(())
}

#[test]
fn left_to_assign() -> Result<()> {
    let connection = create_test_db();
    let mut service = Service::new(connection);

    let group = service.create_category_group("")?;
    let c1 = service.create_category("", group.id)?;
    let c2 = service.create_category("", group.id)?;
    let account = service.create_account("", AccountType::Cash)?;

    service
        .create_income()
        .amount(Money::new(500))
        .account(account.id)
        .submit()?;

    service.create_budget(CreateBudgetOpts {
        category_id: c1.id,
        ..Default::default()
    })?;

    service.create_budget(CreateBudgetOpts {
        category_id: c2.id,
        ..Default::default()
    })?;

    service.assign_money(
        c1.id,
        Money::new(100),
        ZonedDateTime::now().date().year_month(),
    )?;
    service.assign_money(
        c2.id,
        Money::new(300),
        ZonedDateTime::now().date().year_month(),
    )?;

    let left_to_assign = service.left_to_assign(ZonedDateTime::now().date())?;
    assert_eq!(left_to_assign, Money::new(100));
    Ok(())
}

#[test]
fn exclude_correction_transaction_from_left_to_assign() -> Result<()> {
    let connection = create_test_db();
    let service = Service::new(connection);
    let account = service.create_account("", AccountType::Cash)?;

    service
        .create_income()
        .amount(Money::new(500))
        .account(account.id)
        .submit()?;

    service
        .create_income()
        .amount(Money::new(200))
        .account(account.id)
        .kind(TransactionKind::Correction)
        .submit()?;

    let left_to_assign = service.left_to_assign(ZonedDateTime::now().date())?;
    assert_eq!(left_to_assign, Money::new(500));
    Ok(())
}

#[test]
fn left_to_assign_excludes_future_transactions() -> Result<()> {
    let connection = create_test_db();
    let service = Service::new(connection);
    let cash_account = service.create_account("Cash account", AccountType::Cash)?;
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;

    let today = ZonedDateTime::now().date();

    service
        .create_income()
        .amount(Money::new(500))
        .date(today + 1.month())
        .account(cash_account.id)
        .submit()?;

    service
        .create_income()
        .amount(Money::new(100))
        .date(today)
        .account(cash_account.id)
        .submit()?;

    let left_to_assign = service.left_to_assign(today)?;
    assert_eq!(left_to_assign, Money::new(100));

    service.create_budget(CreateBudgetOpts {
        category_id: category.id,
        month: Some(today),
        amount: Some(Money::new(80)),
    })?;
    service.create_budget(CreateBudgetOpts {
        category_id: category.id,
        month: Some(today + 1.month()),
        amount: Some(Money::new(50)),
    })?;

    let left_to_assign = service.left_to_assign(today)?;
    assert_eq!(left_to_assign, Money::new(20));
    Ok(())
}

#[test]
fn left_to_assign_excludes_transfers_to_credit_accounts() -> Result<()> {
    let connection = create_test_db();
    let service = Service::new(connection);
    let cash_account = service.create_account("Cash account", AccountType::Cash)?;
    let credit_account = service.create_account("Credit account", AccountType::Credit)?;

    service
        .create_income()
        .amount(Money::new(500))
        .account(cash_account.id)
        .submit()?;

    let left_to_assign = service.left_to_assign(ZonedDateTime::now().date())?;
    assert_eq!(left_to_assign, Money::new(500));

    service
        .create_transfer()
        .accounts(cash_account.id, credit_account.id)
        .amount(Money::new(100))
        .submit()?;
    let left_to_assign = service.left_to_assign(ZonedDateTime::now().date())?;
    assert_eq!(left_to_assign, Money::new(500));
    Ok(())
}

#[test]
fn left_to_assign_excludes_transfers_to_cash_accounts() -> Result<()> {
    let connection = create_test_db();
    let service = Service::new(connection);
    let cash_account = service.create_account("Cash account", AccountType::Cash)?;
    let savings_account = service.create_account("Savings account", AccountType::Cash)?;

    service
        .create_income()
        .amount(Money::new(500))
        .account(cash_account.id)
        .submit()?;

    let left_to_assign = service.left_to_assign(ZonedDateTime::now().date())?;
    assert_eq!(left_to_assign, Money::new(500));

    service
        .create_transfer()
        .accounts(cash_account.id, savings_account.id)
        .amount(Money::new(100))
        .submit()?;
    let left_to_assign = service.left_to_assign(ZonedDateTime::now().date())?;
    assert_eq!(left_to_assign, Money::new(500));
    Ok(())
}

#[test]
fn create_account() -> Result<()> {
    let connection = create_test_db();
    let service = Service::new(connection);
    let account = service.create_account("My account", AccountType::Cash)?;
    assert_eq!(account.name, "My account");

    let connection = service.connection();
    let name = connection.query_one(
        "SELECT name FROM accounts WHERE id=?",
        [account.id.to_string()],
        |row| row.get::<_, String>(0),
    )?;
    let account_type = connection.query_one(
        "SELECT t.title FROM accounts a JOIN account_types t ON t.id == a.account_type_id WHERE a.id=?",
        [account.id.to_string()],
        |row| row.get::<_, String>(0),
    )?;
    assert_eq!(name, account.name);
    assert_eq!(account_type, "Cash");
    Ok(())
}

#[test]
fn create_category() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let group = service.create_category_group("")?;
    let category = service.create_category("Groceries", group.id)?;
    assert_eq!(category.title, "Groceries");

    service
        .connection()
        .query_one("SELECT * FROM categories", [], |row| {
            let title: String = row.get("title")?;
            assert_eq!(title, "Groceries");
            Ok(())
        })?;
    Ok(())
}

#[test]
fn move_category() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;

    let group = service.create_category_group("")?;
    let group2 = service.create_category_group("")?;
    let category = service.create_category("Groceries", group.id)?;
    let category = service.move_category(category.id, group2.id)?;

    assert_eq!(category.group_id, group2.id);

    service
        .connection()
        .query_one("SELECT * FROM categories", [], |row| {
            let group_id: String = row.get("group_id")?;
            assert_eq!(group_id, group2.id.to_string());
            Ok(())
        })?;
    Ok(())
}

#[test]
fn create_category_group() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let group = service.create_category_group("Wants")?;
    assert_eq!(group.title, "Wants");

    service.connection().query_one(
        "SELECT * FROM category_groups WHERE id = ?",
        [group.id.to_string()],
        |row| {
            let deleted_at: Option<i64> = row.get("deleted_at")?;
            let id: String = row.get("id")?;
            let title: String = row.get("title")?;
            let is_meta: bool = row.get("is_meta")?;

            assert!(deleted_at.is_none());
            assert_eq!(title, "Wants");
            assert!(!is_meta);
            assert_eq!(group.id.to_string(), id);
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn cannot_delete_credit_payment_category_group() -> Result<()> {
    let service = Service::open_in_memory()?;
    let groups = service.fetch_category_groups()?;
    assert_eq!(groups.len(), 1);
    let credit_payments = groups
        .iter()
        .find(|group| group.kind == GroupKind::CreditPayment)
        .unwrap();
    let result = service.delete_category_group(credit_payments.id);
    assert!(result.is_err());
    assert_eq!(
        result.err().unwrap().to_string(),
        "The Credit payment category group cannot be deleted"
    );

    let groups = service.fetch_category_groups()?;
    assert_eq!(groups.len(), 1);
    Ok(())
}

#[test]
fn cannot_delete_meta_category() -> Result<()> {
    let service = Service::open_in_memory()?;
    service.create_account("", AccountType::Credit)?;
    service.check_credit_account_categories()?;

    let categories = service.fetch_categories()?;
    let category = categories
        .iter()
        .find(|category| matches!(category.kind, CategoryKind::CreditPayment { .. }))
        .unwrap();
    let result = service.delete_category(category.id);
    assert!(result.is_err());
    assert_eq!(
        result.err().unwrap().to_string(),
        "Credit payment categories cannot be deleted"
    );

    // Make sure it hasn't been deleted
    let categories = service.fetch_categories()?;
    assert_eq!(categories.len(), 1);
    Ok(())
}

#[test]
fn update_category_group() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let group = service.create_category_group("Wants")?;
    service.update_category_group(group.id, "Needs")?;

    service.connection().query_one(
        "SELECT * FROM category_groups where id = ?",
        [group.id.to_string()],
        |row| {
            let title: String = row.get("title")?;
            assert_eq!(title, "Needs");
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn create_budget() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let group = service.create_category_group("")?;
    let category = service.create_category("Groceries", group.id)?;

    let opts = CreateBudgetOpts {
        category_id: category.id,
        month: Some(date(1990, 12, 31)),
        amount: Some(Money::new(200)),
    };
    let budget = service.create_budget(opts)?;

    assert_eq!(budget.month, 12);
    assert_eq!(budget.year, 1990);
    assert_eq!(budget.amount, Money::new(200));
    assert_eq!(budget.category_id, category.id);

    service
        .connection()
        .query_one("SELECT * FROM budgets", [], |row| {
            let category_id: String = row.get("category_id")?;
            let amount: i64 = row.get("amount")?;
            let year: i64 = row.get("year")?;
            let month: i64 = row.get("month")?;
            assert_eq!(category_id, category.id.to_string());
            assert_eq!(amount, Money::new(200).inner());
            assert_eq!(year, 1990);
            assert_eq!(month, 12);
            Ok(())
        })?;
    Ok(())
}

#[test]
fn fetch_budgets_by_month() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let group = service.create_category_group("")?;
    let category = service.create_category("Groceries", group.id)?;

    let opts = CreateBudgetOpts {
        category_id: category.id,
        month: Some(date(1990, 12, 31)),
        amount: Some(Money::new(200)),
    };
    let budget1 = service.create_budget(opts)?;
    let budget2 = service.create_budget(CreateBudgetOpts {
        category_id: category.id,
        ..Default::default()
    })?;

    let budgets = service.fetch_budgets_by_month(ZonedDateTime::now().date())?;
    assert!(budgets.contains(&budget2));
    assert!(!budgets.contains(&budget1));
    Ok(())
}

#[test]
fn create_expense_fails_with_no_accounts() -> mukwa_core::Result<()> {
    let mut connection = Connection::open_in_memory()?;
    let mut migrator = Migrator::new();
    migrator.load_embedded()?;
    migrator.migrate(&mut connection)?;
    let service = Service::new(connection);
    let result = service.create_expense().submit();
    assert!(result.is_err());
    Ok(())
}

#[test]
fn create_income_fails_with_no_accounts() -> mukwa_core::Result<()> {
    let mut connection = Connection::open_in_memory()?;
    let mut migrator = Migrator::new();
    migrator.load_embedded()?;
    migrator.migrate(&mut connection)?;
    let service = Service::new(connection);
    let result = service.create_expense().submit();
    assert!(result.is_err());
    Ok(())
}

#[test]
fn create_expense_uses_first_account() -> mukwa_core::Result<()> {
    let connection = create_test_db();
    let service = Service::new(connection);
    let account = service.create_account("", AccountType::Cash)?;
    let transaction = service.create_expense().submit()?;
    assert_eq!(transaction.sender_id.unwrap(), account.id);
    Ok(())
}

#[test]
fn create_income_uses_first_account() -> mukwa_core::Result<()> {
    let connection = create_test_db();
    let service = Service::new(connection);
    let account = service.create_account("", AccountType::Cash)?;
    let transaction = service.create_expense().submit()?;
    assert_eq!(transaction.sender_id.unwrap(), account.id);
    Ok(())
}

#[test]
fn total_spent() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    service.create_account("", AccountType::Cash)?;

    let date = date(2020, 12, 14);
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    service
        .create_expense()
        .amount(Money::new(500))
        .date(date)
        .category(category.id)
        .submit()?;
    service
        .create_expense()
        .amount(Money::new(150))
        .date(date)
        .category(category.id)
        .submit()?;

    let total = service.total_spent(category.id, date)?;
    assert_eq!(total, Money::new(650));
    Ok(())
}

#[test]
fn total_spent_credit_payments() -> Result<()> {
    let service = Service::open_in_memory()?;
    let cash_account = service.create_account("", AccountType::Cash)?;
    let credit_account = service.create_account("", AccountType::Credit)?;

    service
        .create_transfer()
        .amount(Money::new(500))
        .accounts(cash_account.id, credit_account.id)
        .submit()?;
    service.check_credit_account_categories()?;
    let categories = service.fetch_categories()?;
    let category = &categories[0];
    let total = service.total_spent(category.id, ZonedDateTime::now().date())?;
    assert_eq!(total, Money::new(500));
    Ok(())
}

#[test]
fn total_spent_in_group() -> Result<()> {
    let service = Service::open_in_memory()?;
    service.create_account("", AccountType::Cash)?;

    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;

    service
        .create_expense()
        .amount(Money::new(500))
        .date(ZonedDateTime::now().date())
        .category(category.id)
        .submit()?;
    service
        .create_expense()
        .category(category.id)
        .amount(Money::new(150))
        .date(ZonedDateTime::now().date())
        .submit()?;

    let total = service.total_spent_in_group(group.id, ZonedDateTime::now().date())?;
    assert_eq!(total, Money::new(650));
    Ok(())
}

#[test]
fn total_assigned_in_group() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    service.create_account("", AccountType::Cash)?;

    let group = service.create_category_group("")?;
    let group2 = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    let category2 = service.create_category("", group.id)?;
    service.create_budget(CreateBudgetOpts {
        amount: Some(Money::new(500)),
        category_id: category.id,
        ..Default::default()
    })?;
    service.create_budget(CreateBudgetOpts {
        amount: Some(Money::new(250)),
        category_id: category2.id,
        ..Default::default()
    })?;

    let t1 = service.total_assigned_in_group(group.id, ZonedDateTime::now().date())?;
    let t2 = service.total_assigned_in_group(group2.id, ZonedDateTime::now().date())?;

    assert_eq!(t1, Money::new(750));
    assert_eq!(t2, Money::ZERO);
    Ok(())
}

#[test]
fn total_spent_in_group_only_counts_category_once() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    service.create_account("", AccountType::Cash)?;

    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    service.create_category("", group.id)?;
    service.create_category("", group.id)?;
    service
        .create_expense()
        .amount(Money::new(500))
        .category(category.id)
        .date(ZonedDateTime::now().date())
        .submit()?;

    let total = service.total_spent_in_group(group.id, ZonedDateTime::now().date())?;
    assert_eq!(total, Money::new(500));
    Ok(())
}

#[test]
fn total_spent_filters_by_date() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    service.create_account("", AccountType::Cash)?;

    let date = date(2020, 12, 14);
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    service
        .create_expense()
        .amount(Money::new(500))
        .category(category.id)
        .date(jiff::civil::date(2020, 11, 1))
        .submit()?;
    service
        .create_expense()
        .amount(Money::new(150))
        .date(date)
        .category(category.id)
        .submit()?;

    let total = service.total_spent(category.id, date)?;
    assert_eq!(total, Money::new(150));
    Ok(())
}

#[test]
fn account_balance() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;

    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    service
        .create_expense()
        .amount(Money::new(500))
        .account(account.id)
        .category(category.id)
        .submit()?;
    service
        .create_income()
        .amount(Money::new(700))
        .account(account.id)
        .submit()?;

    let total = service.account_balance(account.id, ZonedDateTime::now().date())?;
    assert_eq!(total, Money::new(200));
    Ok(())
}

#[test]
fn account_balance_income_integer_overflow() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;
    service
        .create_income()
        .amount(Money::MAX)
        .account(account.id)
        .submit()?;
    service
        .create_income()
        .amount(Money::new(200))
        .account(account.id)
        .submit()?;

    let total = service.account_balance(account.id, ZonedDateTime::now().date())?;
    assert_eq!(total, Money::MAX);
    Ok(())
}

#[test]
fn account_balance_expense_integer_overflow() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;
    service
        .create_expense()
        .amount(Money::MAX)
        .account(account.id)
        .submit()?;
    service
        .create_expense()
        .amount(Money::new(200))
        .account(account.id)
        .submit()?;

    assert!(
        service
            .account_balance(account.id, ZonedDateTime::now().date())
            .is_ok()
    );
    Ok(())
}

#[test]
fn account_balance_negative() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;

    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    service
        .create_expense()
        .amount(Money::new(900))
        .account(account.id)
        .category(category.id)
        .submit()?;
    service
        .create_income()
        .amount(Money::new(700))
        .account(account.id)
        .submit()?;

    let total = service.account_balance(account.id, ZonedDateTime::now().date())?;
    assert_eq!(total, Money::new(-200));
    Ok(())
}

#[test]
fn account_balance_with_no_transactions() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;

    let group = service.create_category_group("")?;
    service.create_category("", group.id)?;
    service
        .create_income()
        .account(account.id)
        .amount(Money::new(700))
        .submit()?;

    let total = service.account_balance(Uuid::now_v7(), ZonedDateTime::now().date())?;
    assert_eq!(total, Money::ZERO);
    Ok(())
}

#[test]
fn account_balance_filters_by_date() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;

    service
        .create_expense()
        .amount(Money::new(500))
        .account(account.id)
        .date(date(2025, 11, 30))
        .submit()?;
    service
        .create_income()
        .amount(Money::new(700))
        .account(account.id)
        .date(date(2025, 12, 1))
        .submit()?;

    let total = service.account_balance(account.id, date(2025, 11, 30))?;
    assert_eq!(total, Money::new(-500));
    Ok(())
}

#[test]
fn delete_transaction() -> mukwa_core::Result<()> {
    let connection = create_test_db();

    let service = Service::new(connection);
    service.create_account("", AccountType::Cash)?;

    let transaction = service.create_expense().submit()?;
    service.delete_transaction(transaction.id)?;
    let transactions = service.fetch_transactions()?;
    assert!(transactions.is_empty());

    Ok(())
}

#[test]
fn duplicate_transaction() -> mukwa_core::Result<()> {
    let connection = create_test_db();

    let service = Service::new(connection);
    service.create_account("", AccountType::Cash)?;

    let transaction = service.create_expense().submit()?;
    service.duplicate_transaction(transaction.id)?;
    let transactions = service.fetch_transactions()?;
    assert_eq!(transactions.len(), 2);
    assert_eq!(transactions[0].date, transactions[1].date);
    assert_eq!(transactions[0].amount, transactions[1].amount);
    assert_eq!(
        transactions[0].sender_id.unwrap(),
        transactions[1].sender_id.unwrap()
    );
    assert_eq!(transactions[0].category_id, transactions[1].category_id);

    Ok(())
}

#[test]
fn set_transaction_date() -> mukwa_core::Result<()> {
    let connection = create_test_db();

    let service = Service::new(connection);
    let account = service.create_account("", AccountType::Cash)?;

    let transaction = service.create_expense().account(account.id).submit()?;
    let date = date(200, 12, 22);
    let transaction = service.set_transaction_date(transaction.id, date)?;
    assert_eq!(transaction.date, date);
    service
        .connection()
        .query_one("SELECT * FROM transactions", [], |row| {
            let transaction_date: String = row.get("transaction_date")?;
            assert_eq!(transaction_date, date.to_string());
            Ok(())
        })?;
    Ok(())
}

#[test]
fn set_transaction_account() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;
    let account2 = service.create_account("", AccountType::Cash)?;

    let transaction = service.create_expense().account(account.id).submit()?;
    let transaction = service.set_transaction_account(transaction.id, account2.id)?;
    assert_eq!(transaction.sender_id.unwrap(), account2.id);
    service
        .connection()
        .query_one("SELECT * FROM transactions", [], |row| {
            let sender_id: String = row.get("sender_id")?;
            assert_eq!(sender_id, account2.id.to_string());
            Ok(())
        })?;
    Ok(())
}

#[test]
fn set_transaction_outflow() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;

    let transaction = service.create_expense().account(account.id).submit()?;
    let transaction = service.set_transaction_outflow(transaction.id, Money::new(500))?;
    assert_eq!(transaction.amount, Money::new(500));
    service
        .connection()
        .query_one("SELECT * FROM transactions", [], |row| {
            let amount: i64 = row.get("amount")?;
            assert_eq!(amount, Money::new(500).inner());
            Ok(())
        })?;
    Ok(())
}

#[test]
fn set_transaction_inflow_for_expense() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;

    let transaction = service.create_expense().account(account.id).submit()?;
    let transaction = service.set_transaction_inflow(transaction.id, Money::new(500))?;
    assert_eq!(transaction.amount, Money::new(500));
    assert_eq!(transaction.transaction_type(), TransactionType::Income);
    assert_eq!(transaction.receiver_id.unwrap(), account.id);
    Ok(())
}

#[test]
fn set_transaction_inflow_for_transfer() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;
    let account2 = service.create_account("", AccountType::Cash)?;

    let transaction = service
        .create_transfer()
        .accounts(account.id, account2.id)
        .amount(Money::new(200))
        .submit()?;
    let transaction = service.set_transaction_inflow(transaction.id, Money::new(500))?;
    assert_eq!(transaction.amount, Money::new(500));
    assert_eq!(transaction.transaction_type(), TransactionType::Transfer);
    assert_eq!(transaction.sender_id.unwrap(), account.id);
    assert_eq!(transaction.receiver_id.unwrap(), account2.id);
    Ok(())
}

#[test]
fn set_transaction_category() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    service.create_account("", AccountType::Cash)?;

    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    let transaction = service.create_expense().submit()?;
    let transaction = service.set_transaction_category(transaction.id, category.id)?;
    assert_eq!(transaction.category_id.unwrap(), category.id);
    service
        .connection()
        .query_one("SELECT * FROM transactions", [], |row| {
            let category_id: String = row.get("category_id")?;
            assert_eq!(category_id, category_id.to_string());
            Ok(())
        })?;
    Ok(())
}

#[test]
fn can_only_set_category_for_expenses() -> mukwa_core::Result<()> {
    let connection = create_test_db();

    let service = Service::new(connection);
    let account = service.create_account("", AccountType::Cash)?;

    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    let transaction = service
        .create_income()
        .amount(Money::new(300))
        .account(account.id)
        .submit()?;
    let result = service.set_transaction_category(transaction.id, category.id);
    assert!(result.is_err());
    service
        .connection()
        .query_one("SELECT * FROM transactions", [], |row| {
            let category_id: Option<String> = row.get("category_id")?;
            assert!(category_id.is_none());
            Ok(())
        })?;
    Ok(())
}

#[test]
fn cannot_set_meta_categories() -> mukwa_core::Result<()> {
    let connection = create_test_db();

    let service = Service::new(connection);
    let account = service.create_account("", AccountType::Credit)?;

    let categories = service.fetch_categories()?;
    let transaction = service
        .create_income()
        .amount(Money::new(300))
        .account(account.id)
        .submit()?;
    let result = service.set_transaction_category(transaction.id, categories[0].id);
    assert!(result.is_err());
    service
        .connection()
        .query_one("SELECT * FROM transactions", [], |row| {
            let category_id: Option<String> = row.get("category_id")?;
            assert!(category_id.is_none());
            Ok(())
        })?;
    Ok(())
}

#[test]
fn set_transaction_note() -> mukwa_core::Result<()> {
    let connection = create_test_db();
    let service = Service::new(connection);
    let account = service.create_account("", AccountType::Cash)?;

    let transaction = service.create_expense().account(account.id).submit()?;
    let transaction = service.set_transaction_note(transaction.id, "Shoprite")?;
    assert_eq!(transaction.note.unwrap(), "Shoprite");
    service
        .connection()
        .query_one("SELECT * FROM transactions", [], |row| {
            let note: String = row.get("note")?;
            assert_eq!(note, "Shoprite");
            Ok(())
        })?;

    Ok(())
}

#[test]
fn fetch_accounts() -> mukwa_core::Result<()> {
    let connection = create_test_db();
    let service = Service::new(connection);
    let a1 = service.create_account("My account", AccountType::Cash)?;
    let a2 = service.create_account("My account", AccountType::Cash)?;

    let accounts = service.fetch_accounts()?;
    assert_eq!(accounts.len(), 2);
    assert!(accounts.contains(&a1));
    assert!(accounts.contains(&a2));
    Ok(())
}

#[test]
fn fetch_transactions() -> mukwa_core::Result<()> {
    let connection = create_test_db();
    let service = Service::new(connection);
    service.create_account("My account", AccountType::Cash)?;

    let t1 = service.create_expense().submit()?;
    let t2 = service.create_expense().submit()?;
    let t3 = service.create_expense().submit()?;

    let transactions = service.fetch_transactions()?;
    assert_eq!(transactions.len(), 3);
    assert!(transactions.contains(&t1));
    assert!(transactions.contains(&t2));
    assert!(transactions.contains(&t3));
    Ok(())
}

#[test]
fn fetch_categories() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let group = service.create_category_group("")?;
    let c1 = service.create_category("", group.id)?;
    let c2 = service.create_category("", group.id)?;
    let c3 = service.create_category("", group.id)?;

    let categories = service.fetch_categories()?;
    assert_eq!(categories.len(), 3);
    assert!(categories.contains(&c1));
    assert!(categories.contains(&c2));
    assert!(categories.contains(&c3));
    Ok(())
}

#[test]
fn fetch_category_groups() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let g1 = service.create_category_group("Needs")?;
    let g2 = service.create_category_group("Wants")?;
    let g3 = service.create_category_group("Investments & Savings")?;

    let category_groups = service.fetch_category_groups()?;
    assert!(category_groups.contains(&g1));
    assert!(category_groups.contains(&g2));
    assert!(category_groups.contains(&g3));
    Ok(())
}

#[test]
fn fetch_or_init_budgets() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let group = service.create_category_group("")?;
    let c1 = service.create_category("", group.id)?;
    service.create_category("", group.id)?;
    service.create_category("", group.id)?;

    service.create_budget(CreateBudgetOpts {
        category_id: c1.id,
        ..Default::default()
    })?;

    let budgets = service.fetch_or_init_budgets(ZonedDateTime::now().date())?;

    assert_eq!(budgets.len(), 3);
    Ok(())
}

#[test]
fn fetch_or_init_budgets_in_different_month() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let group = service.create_category_group("")?;
    let c1 = service.create_category("", group.id)?;

    service.create_budget(CreateBudgetOpts {
        category_id: c1.id,
        month: Some(ZonedDateTime::now().date()),
        ..Default::default()
    })?;

    let budgets = service.fetch_or_init_budgets(date(2000, 1, 1))?;

    assert_eq!(budgets.len(), 1);
    assert_eq!(budgets[0].month, 1);
    assert_eq!(budgets[0].year, 2000);
    Ok(())
}

#[test]
fn fetch_empty_accounts() -> mukwa_core::Result<()> {
    let connection = create_test_db();
    let service = Service::new(connection);
    let accounts = service.fetch_accounts()?;
    assert!(accounts.is_empty());
    Ok(())
}

#[test]
fn cant_create_duplicate_budgets() -> mukwa_core::Result<()> {
    let connection = create_test_db();
    let service = Service::new(connection);
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    let opts = CreateBudgetOpts {
        category_id: category.id,
        month: Some(date(2020, 1, 1)),
        amount: Some(Money::ZERO),
    };
    service.create_budget(opts)?;
    let result = service.create_budget(opts);
    assert!(result.is_err());
    Ok(())
}

#[test]
fn min_budget_amount_is_zero() -> mukwa_core::Result<()> {
    let connection = create_test_db();
    let service = Service::new(connection);
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    let opts = CreateBudgetOpts {
        category_id: category.id,
        month: Some(date(2020, 1, 1)),
        amount: Some(Money::new(-200)),
    };
    let result = service.create_budget(opts);
    assert!(result.is_err());
    Ok(())
}

#[test]
fn set_payee_on_an_expense() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;
    let account2 = service.create_account("", AccountType::Cash)?;

    let expense = service.create_expense().account(account.id).submit()?;
    let transfer = service.set_transaction_payee(expense.id, account2.id)?;

    assert_eq!(transfer.transaction_type(), TransactionType::Transfer);
    assert_eq!(transfer.sender_id.unwrap(), account.id);
    assert_eq!(transfer.receiver_id.unwrap(), account2.id);

    service
        .connection()
        .query_one("SELECT * FROM transactions", [], |row| {
            let sender_id: String = row.get("sender_id")?;
            let receiver_id: String = row.get("receiver_id")?;
            assert_eq!(sender_id, account.id.to_string());
            assert_eq!(receiver_id, account2.id.to_string());
            Ok(())
        })?;
    Ok(())
}

#[test]
fn set_payee_on_an_income() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;
    let account2 = service.create_account("", AccountType::Cash)?;

    let expense = service.create_income().account(account.id).submit()?;
    let transfer = service.set_transaction_payee(expense.id, account2.id)?;

    assert_eq!(transfer.transaction_type(), TransactionType::Transfer);
    assert_eq!(transfer.sender_id.unwrap(), account2.id);
    assert_eq!(transfer.receiver_id.unwrap(), account.id);

    service
        .connection()
        .query_one("SELECT * FROM transactions", [], |row| {
            let sender_id: String = row.get("sender_id")?;
            let receiver_id: String = row.get("receiver_id")?;
            assert_eq!(sender_id, account2.id.to_string());
            assert_eq!(receiver_id, account.id.to_string());
            Ok(())
        })?;
    Ok(())
}

#[test]
fn set_payee_sets_category_to_null() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;
    let account2 = service.create_account("", AccountType::Cash)?;
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;

    let expense = service
        .create_expense()
        .account(account.id)
        .category(category.id)
        .submit()?;
    let transfer = service.set_transaction_payee(expense.id, account2.id)?;

    assert!(transfer.category_id.is_none());

    service
        .connection()
        .query_one("SELECT * FROM transactions", [], |row| {
            let category_id: Option<String> = row.get("category_id")?;
            assert!(category_id.is_none());
            Ok(())
        })?;
    Ok(())
}

#[test]
fn delete_category() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    service.delete_category(category.id)?;
    let row = service
        .connection()
        .query_row("SELECT * FROM categories", [], |row| {
            Ok(Category::try_from(row).unwrap())
        })
        .optional()?;
    assert!(row.is_none());
    Ok(())
}

#[test]
fn delete_category_group() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let group = service.create_category_group("")?;
    let groups = service.fetch_category_groups()?;
    assert!(groups.contains(&group));

    service.delete_category_group(group.id)?;
    let groups = service.fetch_category_groups()?;
    assert!(!groups.contains(&group));
    Ok(())
}

#[test]
fn delete_category_group_deletes_categories_in_group() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let group = service.create_category_group("")?;
    service.create_category("", group.id)?;
    service.create_category("", group.id)?;
    service.create_category("", group.id)?;
    service.delete_category_group(group.id)?;

    let categories = service.fetch_categories()?;
    assert!(categories.is_empty());
    Ok(())
}

#[test]
fn delete_category_with_dependants() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    service.create_account("", AccountType::Cash)?;
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    service.create_expense().category(category.id).submit()?;
    service.delete_category(category.id)?;

    let row = service
        .connection()
        .query_row("SELECT * FROM categories", [], |row| {
            Ok(Category::try_from(row).unwrap())
        })
        .optional()?;
    assert!(row.is_none());

    let transactions = service.fetch_transactions()?;
    assert!(transactions[0].category_id.is_none());
    Ok(())
}
#[test]
fn delete_category_deletes_budget() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    service.create_account("", AccountType::Cash)?;
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    service.create_budget(CreateBudgetOpts {
        category_id: category.id,
        month: Some(date(2020, 1, 1)),
        ..Default::default()
    })?;
    service.delete_category(category.id)?;
    let budgets = service.fetch_budgets_by_month(date(2020, 1, 1))?;
    assert!(budgets.is_empty());
    Ok(())
}

#[test]
fn delete_account() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("My account", AccountType::Cash)?;

    let len = service.fetch_accounts()?.len();

    let accounts = service.fetch_accounts()?;
    assert!(accounts.contains(&account));
    service.delete_account(account.id)?;

    let accounts = service.fetch_accounts()?;
    assert_eq!(accounts.len(), len - 1);
    assert!(!accounts.contains(&account));
    Ok(())
}

#[test]
fn delete_account_deletes_associated_transactions() -> mukwa_core::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("My account", AccountType::Cash)?;
    let account2 = service.create_account("My account", AccountType::Cash)?;

    service.create_expense().account(account.id).submit()?;
    service.create_income().account(account.id).submit()?;
    service
        .create_transfer()
        .accounts(account.id, account2.id)
        .submit()?;

    let transactions = service.fetch_accounts()?;
    assert_eq!(transactions.len(), 3);

    service.delete_account(account.id)?;
    let transactions = service.fetch_transactions()?;
    assert!(transactions.is_empty());
    Ok(())
}

#[test]
fn create_budget_target() -> Result<()> {
    let mut service = Service::open_in_memory()?;
    let result = service.set_budget_target(Uuid::nil(), Money::new(240));
    assert!(result.is_err());

    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    service.set_budget_target(category.id, Money::new(100))?;
    service
        .connection()
        .query_one("SELECT * FROM budget_targets", (), |row| {
            let category_id = row.get::<_, String>("category_id")?;
            let amount = row.get::<_, i64>("amount")?;
            assert_eq!(category_id, category.id.to_string());
            assert_eq!(amount, Money::new(100).inner());
            Ok(())
        })?;
    Ok(())
}

#[test]
fn set_budget_target() -> Result<()> {
    let mut service = Service::open_in_memory()?;
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    service.set_budget_target(category.id, Money::new(100))?;

    let target = service.get_budget_target(category.id)?;
    assert_eq!(target, Some(Money::new(100)));

    service.set_budget_target(category.id, Money::new(20))?;
    let target = service.get_budget_target(category.id)?;
    assert_eq!(target, Some(Money::new(20)));
    Ok(())
}

#[test]
fn delete_budget_target() -> Result<()> {
    let mut service = Service::open_in_memory()?;
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    service.set_budget_target(category.id, Money::new(100))?;

    let target = service
        .connection()
        .query_one("SELECT * FROM budget_targets", (), |_| Ok(()))
        .optional()?;
    assert!(target.is_some());
    service.delete_budget_target(category.id)?;

    let target = service
        .connection()
        .query_one("SELECT * FROM budget_targets", (), |_| Ok(()))
        .optional()?;
    assert!(target.is_none());
    Ok(())
}

#[test]
fn credit_income_does_not_affect_available_to_spend() -> Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Credit)?;
    service
        .create_income()
        .account(account.id)
        .amount(Money::new(50))
        .submit()?;
    let categories = service.fetch_categories()?;
    let available = service.available_to_spend(categories[0].id, ZonedDateTime::now().date())?;
    assert_eq!(available, Money::ZERO);
    Ok(())
}

#[test]
fn move_money_from_category_to_credit_category() -> Result<()> {
    let service = Service::open_in_memory()?;
    let credit_account = service.create_account("", AccountType::Credit)?;
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    service.create_budget(CreateBudgetOpts {
        amount: Some(Money::new(30)),
        category_id: category.id,
        ..Default::default()
    })?;

    service
        .create_expense()
        .account(credit_account.id)
        .category(category.id)
        .amount(Money::new(50))
        .submit()?;

    let categories = service.fetch_categories()?;
    let credit_category = categories
        .iter()
        .find(|c| matches!(c.kind, CategoryKind::CreditPayment { .. }))
        .unwrap();

    let available = service.available_to_spend(category.id, ZonedDateTime::now().date())?;
    assert_eq!(available, Money::new(-20));
    let available = service.available_to_spend(credit_category.id, ZonedDateTime::now().date())?;
    assert_eq!(available, Money::new(30));
    Ok(())
}

#[test]
fn available_to_spend_credit_categories() -> Result<()> {
    struct TestCase {
        balance: (Date, Money),
        payments: Vec<(Date, Money)>,
        budgets: Vec<(Date, Money)>,
        expenses: Vec<(Date, Money)>,
        expected: (Date, Money),
    }

    let now = ZonedDateTime::now().date();
    let test_cases = [
        TestCase {
            balance: (now, Money::new(100)),
            expenses: vec![],
            budgets: vec![],
            payments: vec![(now, Money::new(50))],
            expected: (now, Money::new(-50)),
        },
        // Overspent payment
        TestCase {
            balance: (now, Money::ZERO),
            expenses: vec![(now, Money::new(50))],
            budgets: vec![],
            payments: vec![(now, Money::new(50))],
            expected: (now, Money::new(-50)),
        },
        // Future transactions don't affect past budgets
        TestCase {
            balance: (now, Money::ZERO),
            expenses: vec![(now + 2.months(), Money::new(50))],
            budgets: vec![(now + 1.month(), Money::new(50))],
            payments: vec![],
            expected: (now + 1.month(), Money::new(50)),
        },
        // Budgets don't affect those in the past
        TestCase {
            balance: (now, Money::ZERO),
            expenses: vec![],
            budgets: vec![(date(1899, 2, 1), Money::new(50))],
            payments: vec![],
            expected: (date(1899, 1, 1), Money::ZERO),
        },
    ];

    for case in test_cases {
        let service = Service::open_in_memory()?;
        let cash_account = service.create_account("", AccountType::Cash)?;
        let credit_account = service.create_account("", AccountType::Credit)?;

        if case.balance.1 > Money::ZERO {
            service
                .create_expense()
                .account(credit_account.id)
                .kind(TransactionKind::StartingBalance)
                .amount(case.balance.1)
                .date(case.balance.0)
                .submit()?;
        }

        let categories = service.fetch_categories()?;
        for (date, money) in case.budgets {
            service.create_budget(CreateBudgetOpts {
                amount: Some(money),
                month: Some(date),
                category_id: categories[0].id,
            })?;
        }

        for (date, money) in case.expenses {
            service
                .create_expense()
                .account(credit_account.id)
                .amount(money)
                .date(date)
                .submit()?;
        }

        for (date, money) in case.payments {
            service
                .create_transfer()
                .accounts(cash_account.id, credit_account.id)
                .amount(money)
                .date(date)
                .submit()?;
        }

        let categories = service.fetch_categories()?;
        let category = &categories[0];

        let available = service.available_to_spend(category.id, case.expected.0)?;
        assert_eq!(available, case.expected.1);
    }
    Ok(())
}

#[test]
fn available_to_spend() -> Result<()> {
    struct TestCase {
        budgets: Vec<(Date, Money)>,
        transactions: Vec<(Date, Money)>,
        expected: (Date, Money),
    }

    let test_cases = [
        TestCase {
            budgets: vec![(date(1999, 12, 31), Money::new(100))],
            transactions: vec![(date(2000, 1, 1), Money::new(20))],
            expected: (date(2000, 1, 1), Money::new(80)),
        },
        TestCase {
            budgets: vec![(date(2026, 1, 1), Money::new(100))],
            transactions: vec![(date(2026, 1, 1), Money::new(120))],
            expected: (date(2026, 1, 1), Money::new(-20)),
        },
        // Future transactions don't affect past budgets
        TestCase {
            budgets: vec![(date(1999, 6, 1), Money::new(100))],
            transactions: vec![(date(2000, 1, 1), Money::new(50))],
            expected: (date(1999, 7, 1), Money::new(100)),
        },
        // Budgets don't affect those in the past
        TestCase {
            budgets: vec![(date(1999, 6, 1), Money::new(100))],
            transactions: vec![],
            expected: (date(1999, 5, 1), Money::ZERO),
        },
        // Budgets rollover into future months
        TestCase {
            budgets: vec![
                (date(2005, 12, 1), Money::new(100)),
                (date(2006, 1, 1), Money::new(50)),
            ],
            transactions: vec![(date(2006, 2, 1), Money::new(30))],
            expected: (date(2006, 7, 1), Money::new(120)),
        },
        // Budget not created yet
        TestCase {
            budgets: vec![],
            transactions: vec![(date(2006, 2, 1), Money::new(30))],
            expected: (date(2006, 2, 1), Money::new(-30)),
        },
        // No budgets or transactions
        TestCase {
            budgets: vec![],
            transactions: vec![],
            expected: (ZonedDateTime::now().date(), Money::ZERO),
        },
    ];

    for case in test_cases {
        let service = Service::open_in_memory()?;
        let group = service.create_category_group("")?;
        let category = service.create_category("", group.id)?;
        for (date, amount) in case.budgets {
            service.create_budget(CreateBudgetOpts {
                amount: Some(amount),
                month: Some(date),
                category_id: category.id,
            })?;
        }
        for (date, amount) in case.transactions {
            service
                .create_expense()
                .category(category.id)
                .date(date)
                .amount(amount)
                .submit()?;
        }

        let amount = service.available_to_spend(category.id, case.expected.0)?;
        assert_eq!(amount, case.expected.1);
    }
    Ok(())
}

#[test]
fn available_to_spend_across_year_boundary() -> Result<()> {
    let service = Service::open_in_memory()?;
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;

    service.create_budget(CreateBudgetOpts {
        amount: Some(Money::new(50)),
        month: Some(date(2025, 12, 1)),
        category_id: category.id,
    })?;
    service
        .create_expense()
        .category(category.id)
        .date(date(2025, 12, 1))
        .amount(Money::new(10))
        .submit()?;
    service
        .create_expense()
        .category(category.id)
        .date(date(2026, 6, 1))
        .amount(Money::new(20))
        .submit()?;

    let amount = service.available_to_spend(category.id, date(2025, 12, 1))?;
    assert_eq!(amount, Money::new(40));
    let amount = service.available_to_spend(category.id, date(2026, 6, 1))?;
    assert_eq!(amount, Money::new(20));
    Ok(())
}

#[test]
fn available_to_spend_filters_by_category() -> Result<()> {
    let service = Service::open_in_memory()?;
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;

    service.create_budget(CreateBudgetOpts {
        amount: Some(Money::new(50)),
        month: Some(date(2026, 5, 1)),
        category_id: category.id,
    })?;
    service
        .create_expense()
        .category(category.id)
        .date(date(2026, 5, 12))
        .amount(Money::new(10))
        .submit()?;
    service
        .create_expense()
        .date(date(2025, 5, 1))
        .amount(Money::new(20))
        .submit()?;

    let amount = service.available_to_spend(category.id, date(2026, 5, 1))?;
    assert_eq!(amount, Money::new(40));
    Ok(())
}

#[test]
fn audit_account() -> Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;
    let account2 = service.create_account("", AccountType::Cash)?;
    service.create_expense().account(account.id).submit()?;
    service.create_income().account(account.id).submit()?;
    service
        .create_transfer()
        .accounts(account.id, account2.id)
        .submit()?;

    for transaction in service.fetch_transactions()? {
        assert!(!transaction.audited);
    }
    service.audit_account(account.id)?;
    for transaction in service.fetch_transactions()? {
        assert!(transaction.audited);
    }
    Ok(())
}

#[test]
fn unlock_all_transactions() -> Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;
    let account2 = service.create_account("", AccountType::Cash)?;
    service.create_expense().account(account.id).submit()?;
    service.create_income().account(account.id).submit()?;
    service
        .create_transfer()
        .accounts(account.id, account2.id)
        .submit()?;

    service.audit_account(account.id)?;
    for transaction in service.fetch_transactions()? {
        assert!(transaction.audited);
    }
    service.unlock_all_transactions(account.id)?;
    for transaction in service.fetch_transactions()? {
        assert!(!transaction.audited);
    }
    Ok(())
}

#[test]
fn audit_account_does_not_affect_other_accounts() -> Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;
    let account2 = service.create_account("", AccountType::Cash)?;
    service.create_expense().account(account.id).submit()?;
    service.create_income().account(account.id).submit()?;
    let t1 = service
        .create_transfer()
        .accounts(account.id, account2.id)
        .submit()?;
    let t2 = service.create_expense().account(account2.id).submit()?;
    service.audit_account(account.id)?;

    let t1 = service.get_transaction(t1.id)?;
    let t2 = service.get_transaction(t2.id)?;
    assert!(t1.audited);
    assert!(!t2.audited);
    Ok(())
}

#[test]
fn unlock_all_transactions_does_not_affect_other_accounts() -> Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;
    let account2 = service.create_account("", AccountType::Cash)?;
    service.create_expense().account(account.id).submit()?;
    service.create_income().account(account.id).submit()?;
    let t1 = service
        .create_transfer()
        .accounts(account.id, account2.id)
        .submit()?;
    let t2 = service.create_expense().account(account2.id).submit()?;
    service.audit_account(account.id)?;
    service.audit_account(account2.id)?;
    service.unlock_all_transactions(account.id)?;

    let t1 = service.get_transaction(t1.id)?;
    let t2 = service.get_transaction(t2.id)?;
    assert!(!t1.audited);
    assert!(t2.audited);
    Ok(())
}

#[rstest]
#[case(10, 20, 10, TransactionType::Income)]
#[case(-25, 0, 25, TransactionType::Income)]
#[case(100, -25, 125, TransactionType::Expense)]
#[case(75, 25, 50, TransactionType::Expense)]
#[case(-75, -100, 25, TransactionType::Expense)]
#[case(0, 50, 50, TransactionType::Income)]
#[case(0, -50, 50, TransactionType::Expense)]
fn balance_correction(
    #[case] account_balance: i64,
    #[case] actual_balance: i64,
    #[case] expected_correction: i64,
    #[case] expected_type: TransactionType,
) -> Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;
    if account_balance > 0 {
        service
            .create_income()
            .account(account.id)
            .amount(Money::new(account_balance.abs()))
            .submit()?;
    } else {
        service
            .create_expense()
            .account(account.id)
            .amount(Money::new(account_balance.abs()))
            .submit()?;
    }
    let correction =
        service.create_correction_transaction(account.id, Money::new(actual_balance))?;
    assert_eq!(correction.amount, Money::new(expected_correction));
    assert_eq!(correction.transaction_type(), expected_type);
    Ok(())
}

#[test]
fn transfers_included_in_balance_correction() -> Result<()> {
    let service = Service::open_in_memory()?;
    let a1 = service.create_account("", AccountType::Cash)?;
    let a2 = service.create_account("", AccountType::Credit)?;

    service
        .create_expense()
        .account(a1.id)
        .amount(Money::new(25))
        .submit()?;
    service
        .create_transfer()
        .accounts(a1.id, a2.id)
        .amount(Money::new(35))
        .submit()?;

    let c1 = service.create_correction_transaction(a1.id, Money::new(10))?;
    assert_eq!(c1.amount, Money::new(70));
    assert_eq!(c1.transaction_type(), TransactionType::Income);
    Ok(())
}

#[test]
fn balance_correction_error_when_balances_are_equal() -> Result<()> {
    let service = Service::open_in_memory()?;
    let a1 = service.create_account("", AccountType::Cash)?;
    service
        .create_income()
        .account(a1.id)
        .amount(Money::new(25))
        .submit()?;
    assert!(
        service
            .create_correction_transaction(a1.id, Money::new(25))
            .is_err()
    );
    Ok(())
}

#[test]
fn cant_delete_audited_transaction() -> crate::Result<()> {
    let service = Service::open_in_memory()?;
    let account = service.create_account("", AccountType::Cash)?;
    let account2 = service.create_account("", AccountType::Cash)?;
    let t1 = service.create_expense().account(account.id).submit()?;
    let t2 = service.create_expense().account(account2.id).submit()?;

    service.audit_account(account.id)?;
    service.delete_transaction(t1.id)?;
    service.delete_transaction(t2.id)?;

    let transactions = service.fetch_transactions()?;
    assert_eq!(transactions.len(), 1);
    assert_eq!(transactions[0].id, t1.id);
    Ok(())
}

#[test]
fn cant_edit_audited_transaction() -> crate::Result<()> {
    let service = Service::open_in_memory()?;
    let group = service.create_category_group("")?;
    let category = service.create_category("", group.id)?;
    let category2 = service.create_category("", group.id)?;

    let account = service.create_account("", AccountType::Cash)?;
    let account2 = service.create_account("", AccountType::Cash)?;

    let mut transaction = service
        .create_expense()
        .amount(Money::new(500))
        .account(account.id)
        .category(category.id)
        .submit()?;

    service.audit_account(account.id)?;
    let _ = service.set_transaction_account(transaction.id, account2.id);
    let _ = service.set_transaction_payee(transaction.id, account2.id);
    let _ = service.set_transaction_outflow(transaction.id, Money::ZERO);
    let _ = service.set_transaction_inflow(transaction.id, Money::ZERO);
    let _ = service.set_transaction_date(transaction.id, date(1999, 1, 1));
    let _ = service.set_transaction_note(transaction.id, "");
    let _ = service.set_transaction_category(transaction.id, category2.id);

    transaction.audited = true;
    let transactions = service.fetch_transactions()?;
    assert_eq!(transaction, transactions[0]);
    Ok(())
}

#[test]
fn confirm_audited_transactions() -> crate::Result<()> {
    let service = Service::open_in_memory()?;

    let account = service.create_account("", AccountType::Cash)?;
    let account2 = service.create_account("", AccountType::Cash)?;

    let transaction = service.create_expense().account(account.id).submit()?;
    let transaction2 = service.create_expense().account(account2.id).submit()?;

    service.mark_as_unconfirmed(transaction.id)?;
    service.mark_as_unconfirmed(transaction2.id)?;
    service.audit_account(account.id)?;

    let ids = service.fetch_unconfirmed_transactions()?;
    assert_eq!(ids.len(), 1);
    assert_eq!(transaction2.id, ids[0]);
    Ok(())
}
