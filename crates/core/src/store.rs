// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use std::{
    error::Error,
    fmt::{Display, Formatter},
    path::Path,
    rc::Rc,
};

use rusqlite::Connection;
use uuid::Uuid;

use crate::service::{Account, AccountType};

type StoreResult<T> = Result<T, StoreError>;

pub trait Store {
    fn fetch_accounts(&self) -> StoreResult<Vec<Account>>;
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
