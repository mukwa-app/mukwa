// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use std::{
    error::Error,
    fmt::{Display, Formatter},
    path::Path,
    rc::Rc,
};

use jiff::civil::Date;
use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::{
    Money, YearMonth,
    service::{Account, AccountType, CategoryKind, GroupKind, Transaction, TransactionKind},
};

type StoreResult<T> = Result<T, StoreError>;

/// Defines the interface for storing user data.
pub trait Store {
    fn fetch_accounts(&self) -> StoreResult<Vec<Account>>;
    fn fetch_transactions(&self) -> StoreResult<Vec<Transaction>>;
    fn fetch_categories(&self) -> StoreResult<Vec<CategoryGroup>>;
    /// Gets the monthly target amount for a category.
    fn budget_target(&self, category_id: Uuid) -> StoreResult<Option<Money>>;

    /// Assign money to a category.
    fn assign_money(&mut self, id: Uuid, amount: Money, date: YearMonth) -> StoreResult<()>;
    /// Creates a monthly target amount for a category.
    fn set_budget_target(&mut self, category_id: Uuid, amount: Money) -> StoreResult<()>;
    fn delete_budget_target(&mut self, category_id: Uuid) -> StoreResult<()>;
}

/// A [`Store`] that stores all data locally in a SQLite database.
#[derive(Clone)]
pub struct LocalStore {
    connection: Rc<Connection>,
}

impl LocalStore {
    /// Constructs a new [`LocalStore`].
    pub fn new(connection: Connection) -> LocalStore {
        LocalStore {
            connection: Rc::new(connection),
        }
    }

    pub(crate) fn from_rc(connection: Rc<Connection>) -> LocalStore {
        LocalStore { connection }
    }

    pub fn open(path: impl AsRef<Path>) -> Result<LocalStore, StoreError> {
        Ok(LocalStore::new(Connection::open(path)?))
    }

    pub fn open_in_memory() -> Result<LocalStore, StoreError> {
        Ok(LocalStore::new(Connection::open_in_memory()?))
    }
}

impl Store for LocalStore {
    fn fetch_accounts(&self) -> StoreResult<Vec<Account>> {
        let mut accounts = vec![];
        let mut stmt = self.connection.prepare_cached("select * from accounts")?;
        let rows = stmt.query_and_then([], |row| {
            let id: String = row.get("id")?;
            let account_type = match row.get::<_, i64>("account_type_id")? {
                1 => Ok(AccountType::Cash),
                2 => Ok(AccountType::Credit),
                _ => Err(StoreError::new(ErrorKind::ParseError)),
            };
            let id = Uuid::parse_str(&id)
                .map_err(|err| StoreError::with_source(ErrorKind::ParseError, err))?;

            let account = Account {
                id,
                name: row.get("name")?,
                account_type: account_type?,
            };
            Ok::<_, StoreError>(account)
        })?;

        for row in rows {
            accounts.push(row?);
        }
        Ok(accounts)
    }

    fn fetch_transactions(&self) -> StoreResult<Vec<Transaction>> {
        let mut transactions = vec![];
        let mut stmt = self
            .connection
            .prepare_cached("select * from transactions")?;
        let rows = stmt.query_and_then([], |row| {
            let id: String = row.get("id")?;
            let sender_id: Option<String> = row.get("sender_id")?;
            let receiver_id: Option<String> = row.get("receiver_id")?;
            let category_id: Option<String> = row.get("category_id")?;
            let note: Option<String> = row.get("note")?;
            let transaction_date: String = row.get("transaction_date")?;
            let amount: i64 = row.get("amount")?;
            let kind: TransactionKind = row
                .get::<_, i64>("kind")?
                .try_into()
                .map_err(|_| StoreError::parse_error())?;

            let category_id = match category_id {
                Some(id) => {
                    let id = Uuid::parse_str(&id)
                        .map_err(|err| StoreError::with_source(ErrorKind::ParseError, err))?;
                    Some(id)
                }
                None => None,
            };

            let sender_id = match sender_id {
                Some(id) => {
                    let id = Uuid::parse_str(&id)
                        .map_err(|err| StoreError::with_source(ErrorKind::ParseError, err))?;
                    Some(id)
                }
                None => None,
            };

            let receiver_id = match receiver_id {
                Some(id) => {
                    let id = Uuid::parse_str(&id)
                        .map_err(|err| StoreError::with_source(ErrorKind::ParseError, err))?;
                    Some(id)
                }
                None => None,
            };

            let audited = row.get::<_, bool>("is_audited")?;
            let id = Uuid::parse_str(&id)
                .map_err(|err| StoreError::with_source(ErrorKind::ParseError, err))?;
            let date = Date::strptime("%Y-%m-%d", transaction_date)
                .map_err(|err| StoreError::with_source(ErrorKind::ParseError, err))?;

            let transaction = Transaction {
                id,
                amount: Money::from_scaled(amount),
                date,
                note,
                sender_id,
                receiver_id,
                category_id,
                kind,
                audited,
            };
            Ok::<_, StoreError>(transaction)
        })?;

        for row in rows {
            transactions.push(row?);
        }
        Ok(transactions)
    }

    fn fetch_categories(&self) -> StoreResult<Vec<CategoryGroup>> {
        let mut stmt = self.connection.prepare_cached("select * from categories")?;
        let categories = stmt
            .query_and_then([], |row| {
                let id: String = row.get("id")?;
                let id = Uuid::parse_str(&id)
                    .map_err(|err| StoreError::with_source(ErrorKind::ParseError, err))?;

                let group_id: String = row.get("group_id")?;
                let group_id = Uuid::parse_str(&group_id)
                    .map_err(|err| StoreError::with_source(ErrorKind::ParseError, err))?;

                let title: String = row.get("title")?;
                let account_id = row
                    .get::<_, Option<String>>("account_id")?
                    .map(|id| Uuid::parse_str(&id).unwrap());

                let kind = match account_id {
                    Some(id) => CategoryKind::CreditPayment { account_id: id },
                    None => CategoryKind::Regular,
                };
                let category = Category {
                    id,
                    title,
                    kind,
                    group_id,
                };
                Ok::<_, StoreError>(category)
            })?
            .collect::<StoreResult<Vec<_>>>()?;

        let mut stmt = self
            .connection
            .prepare_cached("select * from category_groups")?;
        let groups = stmt
            .query_and_then([], |row| {
                let id: String = row.get("id")?;
                let id = Uuid::parse_str(&id)
                    .map_err(|err| StoreError::with_source(ErrorKind::ParseError, err))?;

                let title: String = row.get("title")?;
                let is_meta: bool = row.get("is_meta")?;
                let kind = if is_meta {
                    GroupKind::CreditPayment
                } else {
                    GroupKind::Regular
                };

                let categories: Vec<_> = categories
                    .iter()
                    .map(|c| c.clone())
                    .filter(|c| c.group_id == id)
                    .collect();
                let group = CategoryGroup {
                    id,
                    title: title.to_string(),
                    kind,
                    categories,
                };
                Ok::<_, StoreError>(group)
            })?
            .collect::<StoreResult<Vec<_>>>()?;

        Ok(groups)
    }

    fn assign_money(&mut self, id: Uuid, amount: Money, date: YearMonth) -> StoreResult<()> {
        let sql = "INSERT INTO budgets(id,category_id,amount,month,year)
            VALUES(?1,?2,?3,?4,?5)
            ON CONFLICT (category_id,month,year)
            DO UPDATE SET amount = excluded.amount";
        let mut stmt = self.connection.prepare_cached(sql)?;
        stmt.execute(params![
            Uuid::now_v7().to_string(),
            id.to_string(),
            amount.inner(),
            date.month(),
            date.year()
        ])?;
        Ok(())
    }

    fn budget_target(&self, category_id: Uuid) -> StoreResult<Option<Money>> {
        let sql = "SELECT amount from budget_targets WHERE category_id = ?";
        let amount = self
            .connection
            .query_one(sql, [category_id.to_string()], |row| {
                row.get::<_, i64>(0).map(Money::from_scaled)
            })
            .optional()?;
        Ok(amount)
    }

    fn delete_budget_target(&mut self, category_id: Uuid) -> StoreResult<()> {
        let sql = "DELETE FROM budget_targets WHERE category_id = ?";
        self.connection.execute(sql, [category_id.to_string()])?;
        Ok(())
    }

    fn set_budget_target(&mut self, category_id: Uuid, amount: Money) -> StoreResult<()> {
        if self.budget_target(category_id)?.is_none() {
            let sql = "INSERT INTO budget_targets(category_id,amount) VALUES(?1,?2)";
            self.connection
                .execute(sql, params![category_id.to_string(), amount.inner()])?;
            return Ok(());
        }

        let sql = "UPDATE budget_targets SET amount = ?1 WHERE category_id = ?2";
        self.connection
            .execute(sql, params![amount.inner(), category_id.to_string(),])?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct StoreError {
    kind: ErrorKind,
    source: Option<Box<dyn Error + Send + Sync + 'static>>,
}

impl StoreError {
    fn new(kind: ErrorKind) -> StoreError {
        StoreError { kind, source: None }
    }

    fn parse_error() -> StoreError {
        Self::new(ErrorKind::ParseError)
    }

    fn with_source(kind: ErrorKind, source: impl Error + Send + Sync + 'static) -> StoreError {
        StoreError {
            kind,
            source: Some(Box::new(source)),
        }
    }
}

#[derive(Debug)]
pub enum ErrorKind {
    /// An entity was not found.
    NotFound,
    IO(std::io::Error),
    /// A SQLite error.
    Database(rusqlite::Error),
    /// Failed to parse a row from the database.
    ParseError,
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source
            .as_deref()
            .map(|e| e as &(dyn std::error::Error + 'static))
    }
}

impl From<rusqlite::Error> for StoreError {
    fn from(err: rusqlite::Error) -> Self {
        StoreError {
            kind: ErrorKind::Database(err),
            source: None,
        }
    }
}

impl Display for StoreError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match &self.kind {
            ErrorKind::NotFound => write!(f, "Entity not found"),
            ErrorKind::IO(err) => write!(f, "{err}"),
            ErrorKind::Database(err) => write!(f, "{err}"),
            ErrorKind::ParseError => write!(f, "Failed to parse database row"),
        }
    }
}

#[derive(PartialOrd, PartialEq, Debug, Default, Clone)]
pub struct CategoryGroup {
    pub id: Uuid,
    pub title: String,
    pub kind: GroupKind,
    pub categories: Vec<Category>,
}

#[derive(PartialOrd, PartialEq, Debug, Default, Clone)]
pub struct Category {
    pub id: Uuid,
    pub title: String,
    pub kind: CategoryKind,
    pub group_id: Uuid,
}
