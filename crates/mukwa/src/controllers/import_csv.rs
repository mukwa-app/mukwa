// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use crate::ui::{ComboBoxItem, ImportCsvState, MainWindow};
use jiff::civil::Date;
use mukwa_core::error::ErrorExt;
use mukwa_core::service::Service;
use mukwa_core::{Error, Money};
use native_dialog::DialogBuilder;
use slint::{
    ComponentHandle, DataTransfer, Global, Model, ModelRc, SharedString, ToSharedString, VecModel,
};
use std::collections::HashMap;
use std::str::FromStr;
use tracing::{info, warn};
use uuid::Uuid;

pub fn bind(window: &MainWindow, service: &Service) {
    let csv_state = window.global::<ImportCsvState>();

    // FIXME: panics on unequal lengths
    csv_state.on_csv_combobox_options(|records| {
        let mut combobox_items = vec![];
        if let Some(record) = records.iter().next() {
            for (index, cell) in record.iter().enumerate() {
                let item = ComboBoxItem {
                    text: cell.clone(),
                    value: index.to_shared_string(),
                    ..Default::default()
                };
                combobox_items.push(item);
            }
        }
        ModelRc::new(VecModel::from(combobox_items))
    });

    csv_state.on_read_csv({
        let csv_state = csv_state.as_weak();
        move |data| {
            if let Err(err) = read_csv(data, &csv_state.unwrap()) {
                warn!("Failed to read csv: {err}")
            }
        }
    });

    csv_state.on_open_csv(|| {
        open_csv().unwrap_or_else(|err| {
            warn!("{err}");
            DataTransfer::default()
        })
    });

    csv_state.on_import_transactions({
        let csv_state = csv_state.as_weak();
        let service = service.clone();
        move || {
            let csv_state = csv_state.unwrap();
            match import_transactions(csv_state, &service) {
                Ok(len) => info!("Successfully imported {len} transactions"),
                Err(err) => warn!("Failed to import transactions: {err}"),
            }
        }
    });
}

fn open_csv() -> crate::Result<DataTransfer> {
    let result = DialogBuilder::file()
        .add_filter("CSV file", ["csv"])
        .open_single_file()
        .show()
        .context("Failed to open native dialog")?;

    match result {
        Some(path) => {
            info!("Opened csv file at {:?}", path);
            let mut data = DataTransfer::default();
            data.set_file_paths([path]);
            Ok(data)
        }
        None => {
            warn!("No csv file found");
            Ok(DataTransfer::default())
        }
    }
}

fn read_csv(data: DataTransfer, csv_state: &ImportCsvState) -> crate::Result<()> {
    if !data.has_file_paths() {
        return Err(Error::new("No csv files were chosen"));
    }

    let path = data.file_paths().unwrap().next().unwrap();
    let mut reader = csv::Reader::from_path(path).unwrap();
    let model = VecModel::default();
    for result in reader.records() {
        let record = result.unwrap();
        let cells: Vec<_> = record.iter().map(|s| s.to_shared_string()).collect();
        let inner_model = VecModel::from(cells);
        model.push(ModelRc::new(inner_model));
    }
    let records = ModelRc::new(model);
    csv_state.set_records(records);
    Ok(())
}

fn import_transactions(state: ImportCsvState, service: &Service) -> crate::Result<usize> {
    // TODO: ignore failures?
    let state = state.as_weak();
    let state = state.unwrap();
    let date_index = state.get_date_column_index() as usize;
    let inflow_index = state.get_inflow_column_index() as usize;
    let outflow_index = state.get_outflow_column_index() as usize;
    let note_index = state.get_note_column_index() as usize;
    let account_id = Uuid::parse_str(&state.get_account_id())?;
    let date_format = state.get_date_format();

    let mut transaction_map = HashMap::new();
    let transactions = service.fetch_transactions()?;
    for transaction in transactions {
        transaction_map.insert((transaction.date, transaction.amount), transaction);
    }

    // TODO: add header row option
    // TODO: handle getting index that doesn't exist
    let mut len = 0;
    for record in state.get_records().iter() {
        let record: Vec<SharedString> = record.iter().collect();
        let date = Date::strptime(&date_format, &record[date_index])?;
        let note = &record[note_index];

        let transaction = match Money::from_str(&record[outflow_index]).is_ok() {
            true => {
                let amount = Money::from_str(&record[outflow_index])?;
                if transaction_map.contains_key(&(date, amount)) {
                    continue;
                }
                service
                    .create_expense()
                    .account(account_id)
                    .date(date)
                    .amount(amount)
                    .note(note)
                    .submit()?
            }
            false => {
                let amount = Money::from_str(&record[inflow_index])?;

                if transaction_map.contains_key(&(date, amount)) {
                    continue;
                }

                service
                    .create_income()
                    .account(account_id)
                    .date(date)
                    .amount(amount)
                    .note(note)
                    .submit()?
            }
        };

        service.mark_as_unconfirmed(transaction.id)?;
        len += 1;
    }

    // FIXME
    //app_state.load_transactions()?;
    Ok(len)
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::ui;
    use jiff::civil::date;
    use mukwa_core::service::{AccountType, Service};
    use slint::{ModelRc, ToSharedString, VecModel};

    fn records_to_model(records: Vec<Vec<&str>>) -> ModelRc<ModelRc<SharedString>> {
        let model = VecModel::default();
        for record in records {
            let cells: Vec<_> = record.iter().map(|s| s.to_shared_string()).collect();
            let inner_model = VecModel::from(cells);
            model.push(ModelRc::new(inner_model));
        }
        ModelRc::new(model)
    }

    #[test]
    fn parse_expense() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let window = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let account = service.create_account("", AccountType::Cash)?;
        let csv_state = window.global::<ImportCsvState>();
        let records = vec![vec!["01/12/2024", "50.00", ""]];

        csv_state.set_date_column_index(0);
        csv_state.set_outflow_column_index(1);
        csv_state.set_note_column_index(2);
        csv_state.set_account_id(account.id.to_shared_string());
        csv_state.set_records(records_to_model(records));
        import_transactions(csv_state, &service)?;

        let transactions = service.fetch_transactions()?;
        let transaction = &transactions[0];
        assert_eq!(transaction.date, date(2024, 12, 1));
        assert_eq!(transaction.amount, Money::new(50));
        assert_eq!(transaction.sender_id.unwrap(), account.id);
        assert!(transaction.receiver_id.is_none());
        Ok(())
    }

    #[test]
    fn parse_date() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let window = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let account = service.create_account("", AccountType::Cash)?;
        let csv_state = window.global::<ImportCsvState>();
        let records = vec![vec!["2024/12/31", "50.00", ""]];

        csv_state.set_date_column_index(0);
        csv_state.set_outflow_column_index(1);
        csv_state.set_note_column_index(2);
        csv_state.set_date_format(SharedString::from("%Y/%m/%d"));
        csv_state.set_account_id(account.id.to_shared_string());
        csv_state.set_records(records_to_model(records));
        import_transactions(csv_state, &service)?;

        let transactions = service.fetch_transactions()?;
        let transaction = &transactions[0];
        assert_eq!(transaction.date, date(2024, 12, 31));
        Ok(())
    }

    #[test]
    fn parse_income() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let window = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let account = service.create_account("", AccountType::Cash)?;
        let csv_state = window.global::<ImportCsvState>();
        let records = vec![vec!["01/12/2024", "500.00", ""]];

        csv_state.set_date_column_index(0);
        csv_state.set_inflow_column_index(1);
        csv_state.set_note_column_index(2);
        csv_state.set_account_id(account.id.to_shared_string());
        csv_state.set_records(records_to_model(records));
        import_transactions(csv_state, &service)?;

        let transactions = service.fetch_transactions()?;
        let transaction = &transactions[0];
        assert_eq!(transaction.date, date(2024, 12, 1));
        assert_eq!(transaction.amount, Money::new(500));
        assert_eq!(transaction.receiver_id.unwrap(), account.id);
        assert!(transaction.sender_id.is_none());
        Ok(())
    }

    #[test]
    fn imported_transactions_are_unconfirmed() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let window = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let account = service.create_account("", AccountType::Cash)?;
        let csv_state = window.global::<ImportCsvState>();
        let records = vec![vec!["01/12/2024", "500.00", ""]];

        csv_state.set_date_column_index(0);
        csv_state.set_inflow_column_index(1);
        csv_state.set_note_column_index(2);
        csv_state.set_account_id(account.id.to_shared_string());
        csv_state.set_records(records_to_model(records));
        import_transactions(csv_state, &service)?;

        let transactions = service.fetch_transactions()?;
        let transaction = &transactions[0];
        let unconfirmed_transactions = service.fetch_unconfirmed_transactions()?;
        assert!(unconfirmed_transactions.contains(&transaction.id));
        Ok(())
    }

    #[test]
    fn merge_existing_transactions() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let window = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let account = service.create_account("", AccountType::Cash)?;
        service
            .create_expense()
            .date(date(2024, 12, 31))
            .amount(Money::new(500))
            .submit()?;
        let csv_state = window.global::<ImportCsvState>();
        let records = vec![
            vec!["31/12/2024", "500.00", ""],
            vec!["31/12/2024", "400.00", ""],
        ];

        csv_state.set_date_column_index(0);
        csv_state.set_outflow_column_index(1);
        csv_state.set_note_column_index(2);
        csv_state.set_account_id(account.id.to_shared_string());
        csv_state.set_records(records_to_model(records));
        import_transactions(csv_state, &service)?;

        let transactions = service.fetch_transactions()?;
        assert_eq!(transactions.len(), 2);

        let unconfirmed_transactions = service.fetch_unconfirmed_transactions()?;
        let transaction = &transactions[0];
        let transaction2 = &transactions[1];
        assert!(unconfirmed_transactions.contains(&transaction2.id));
        assert!(!unconfirmed_transactions.contains(&transaction.id));
        Ok(())
    }

    #[test]
    fn parse_empty_records() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let window = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let account = service.create_account("", AccountType::Cash)?;
        let csv_state = window.global::<ui::ImportCsvState>();

        csv_state.set_account_id(account.id.to_shared_string());
        import_transactions(csv_state, &service)?;

        assert!(service.fetch_transactions()?.is_empty());
        Ok(())
    }

    #[test]
    fn read_empty_csv_returns_error() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let window = MainWindow::new().unwrap();
        let csv_state = window.global::<ImportCsvState>();
        let result = read_csv(DataTransfer::default(), &csv_state);
        assert!(result.is_err());
        assert_eq!(csv_state.get_records().iter().len(), 0);
        Ok(())
    }
}
