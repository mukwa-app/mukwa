// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use rusqlite::{Connection, Row};
use std::fmt::{Display, Formatter};
use std::path::Path;
use std::rc::Rc;
use uuid::Uuid;

use crate::{Error, Money};

pub struct StoreError {
    kind: ErrorKind,
}

pub enum ErrorKind {
    /// An entity was not found.
    NotFound,
    IO(std::io::Error),
    /// A SQLite error.
    Database(rusqlite::Error),
    /// Failed to parse a row from the database.
    ParseError,
    /// An error that does not match any [`ErrorKind`].
    Other,
    // Temp, just to have a link to the enum
    JiffError {
        err2: jiff::Error,
    },
}

impl From<rusqlite::Error> for StoreError {
    fn from(err: rusqlite::Error) -> Self {
        StoreError {
            kind: ErrorKind::Database(err),
        }
    }
}

impl Display for StoreError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self.kind {
            ErrorKind::NotFound => write!(f, "Entity not found"),
            _ => write!(f, "<DISPLAY NOT IMPLEMENTED YET>"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Ord, Eq, Default)]
pub struct Account {
    pub id: Uuid,
    pub name: String,
    pub account_type: AccountType,
}

#[derive(PartialOrd, PartialEq, Debug, Clone, Copy, Ord, Eq, Default)]
pub enum AccountType {
    #[default]
    Cash = 1,
    Credit = 2,
}

pub struct Category {}
pub struct CategoryGroup {
    categories: Vec<Category>,
}

pub struct Budget {}

pub struct Transaction {
    confirmed: bool,
}

impl<'a> TryFrom<&Row<'a>> for Account {
    type Error = StoreError;

    fn try_from(value: &Row<'a>) -> Result<Self, Self::Error> {
        let id: String = value.get("id")?;
        let account_type = match value.get::<_, i64>("account_type_id")? {
            1 => Ok(crate::service::AccountType::Cash),
            2 => Ok(crate::service::AccountType::Credit),
            _ => Err(Error::new("Failed to parse account type")),
        };

        let account = crate::service::Account {
            id: Uuid::parse_str(&id)?,
            name: value.get("name")?,
            account_type: account_type?,
        };

        Ok(account)
    }
}

pub struct UpdateTransaction<'s, S: Store> {
    id: Uuid,
    store: &'s mut S,
}

impl<'s, S: Store> UpdateTransaction<'s, S> {
    fn note(mut self, note: &str) -> Self {
        self
    }

    fn submit(self) -> Result<(), StoreError> {
        Ok(())
    }
}

pub trait Store: Clone {
    // TODO: methods might need to be &mut
    fn fetch_accounts(&self) -> Result<Vec<Account>, StoreError>;
    fn fetch_categories(&self) -> Result<Vec<CategoryGroup>, StoreError>;
    fn fetch_budgets(&self) -> Result<Vec<Budget>, StoreError>;
    fn fetch_transactions(&self) -> Result<Vec<Transaction>, StoreError>;

    fn delete_category(&mut self, id: Uuid) -> Result<(), StoreError>;
    fn delete_category_group(&mut self, id: Uuid) -> Result<(), StoreError>;
    fn delete_transaction(&mut self, id: Uuid) -> Result<(), StoreError>;
    fn delete_budget_target(&mut self, category_id: Uuid) -> Result<(), StoreError>;

    /// Creates or updates the budget target for a category.
    fn set_budget_target(&mut self, category_id: Uuid, amount: Money) -> Result<(), StoreError>;
    /// Sets the `is_audited` field of all the account's transactions to `true`.
    fn audit_account(&mut self, id: Uuid) -> Result<(), StoreError>;
    fn unlock_transactions(&mut self, ids: &[Uuid]) -> Result<(), StoreError>;
    fn confirm_transactions(&mut self, ids: &[Uuid]) -> Result<(), StoreError>;
    fn move_category(&mut self, id: Uuid, group_id: Uuid) -> Result<(), StoreError>;
    fn edit_transaction<'s>(
        &'s mut self,
        id: Uuid,
    ) -> Result<UpdateTransaction<'s, Self>, StoreError>;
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

    pub fn open(path: impl AsRef<Path>) -> Result<LocalStore, StoreError> {
        match Connection::open(path) {
            Ok(connection) => Ok(LocalStore::new(connection)),
            Err(err) => {
                let error = StoreError {
                    kind: ErrorKind::Database(err),
                };
                Err(error)
            }
        }
    }
}

impl Store for LocalStore {
    fn fetch_accounts(&self) -> Result<Vec<Account>, StoreError> {
        let mut accounts = vec![];
        let mut stmt = self.connection.prepare_cached("SELECT * FROM accounts")?;
        let rows = stmt.query_and_then([], |row| Account::try_from(row))?;
        for row in rows {
            accounts.push(row?);
        }
        Ok(accounts)
    }

    fn fetch_categories(&self) -> Result<Vec<CategoryGroup>, StoreError> {
        todo!()
    }

    fn fetch_budgets(&self) -> Result<Vec<Budget>, StoreError> {
        todo!()
    }

    fn fetch_transactions(&self) -> Result<Vec<Transaction>, StoreError> {
        todo!()
    }

    fn delete_category(&mut self, id: Uuid) -> Result<(), StoreError> {
        todo!()
    }

    fn delete_category_group(&mut self, id: Uuid) -> Result<(), StoreError> {
        todo!()
    }

    fn delete_transaction(&mut self, id: Uuid) -> Result<(), StoreError> {
        todo!()
    }

    fn delete_budget_target(&mut self, category_id: Uuid) -> Result<(), StoreError> {
        todo!()
    }

    fn set_budget_target(&mut self, category_id: Uuid, amount: Money) -> Result<(), StoreError> {
        todo!()
    }

    fn audit_account(&mut self, id: Uuid) -> Result<(), StoreError> {
        todo!()
    }

    fn unlock_transactions(&mut self, ids: &[Uuid]) -> Result<(), StoreError> {
        todo!()
    }

    fn confirm_transactions(&mut self, ids: &[Uuid]) -> Result<(), StoreError> {
        todo!()
    }

    fn move_category(&mut self, id: Uuid, group_id: Uuid) -> Result<(), StoreError> {
        todo!()
    }

    fn edit_transaction<'s>(
        &'s mut self,
        id: Uuid,
    ) -> Result<UpdateTransaction<'s, Self>, StoreError> {
        todo!()
    }
}
