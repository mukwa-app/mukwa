// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use crate::ui::{ComboBoxItem, ImportCsvState, MainWindow};
use anyhow::bail;
use jiff::civil::Date;
use mukwa_core::Money;
use mukwa_core::error::ErrorExt;
use mukwa_core::service::Service;
use mukwa_macros::{callback, controller};
use native_dialog::DialogBuilder;
use slint::{DataTransfer, Global, Model, ModelRc, SharedString, ToSharedString, VecModel};
use std::collections::HashMap;
use std::rc::Rc;
use std::str::FromStr;
use tracing::{info, warn};
use uuid::Uuid;

pub fn bind(window: &MainWindow, service: &Service) {
    ImportCsvController::bind(window, service);
}

#[derive(Clone)]
struct ImportCsvController {
    state: Rc<ImportCsvState<'static>>,
    service: Service,
}

#[controller(ImportCsvState<'a>)]
impl ImportCsvController {
    fn bind(window: &MainWindow, service: &Service) -> ImportCsvController {
        let state = ImportCsvState::get(window);
        let controller = ImportCsvController {
            state: Rc::new(state.as_weak().unwrap()),
            service: service.clone(),
        };
        controller.register_callbacks(window);
        controller
    }

    #[callback]
    fn open_csv(&self) -> anyhow::Result<DataTransfer> {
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
                anyhow::Ok(data)
            }
            None => {
                warn!("No csv file found");
                anyhow::Ok(DataTransfer::default())
            }
        }
    }

    #[callback]
    fn csv_combobox_options(
        &self,
        records: ModelRc<ModelRc<SharedString>>,
    ) -> ModelRc<ComboBoxItem> {
        // FIXME: panics on unequal lengths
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
    }

    #[callback]
    fn read_csv(&self, data: DataTransfer) -> anyhow::Result<()> {
        if !data.has_file_paths() {
            bail!("No csv files were selected")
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
        self.state.set_records(records);
        anyhow::Ok(())
    }

    #[callback]
    fn import_transactions(&self) -> anyhow::Result<()> {
        let state = &self.state;
        let date_index = state.get_date_column_index() as usize;
        let inflow_index = state.get_inflow_column_index() as usize;
        let outflow_index = state.get_outflow_column_index() as usize;
        let note_index = state.get_note_column_index() as usize;
        let account_id = Uuid::parse_str(&state.get_account_id())?;
        let date_format = state.get_date_format();

        let mut transaction_map = HashMap::new();
        let transactions = self.service.fetch_transactions()?;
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
                    self.service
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

                    self.service
                        .create_income()
                        .account(account_id)
                        .date(date)
                        .amount(amount)
                        .note(note)
                        .submit()?
                }
            };

            self.service.mark_as_unconfirmed(transaction.id)?;
            len += 1;
        }

        info!("Successfully imported {len} transactions");
        anyhow::Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::ui;
    use jiff::civil::date;
    use mukwa_core::service::{AccountType, Service};
    use slint::{ComponentHandle, ModelRc, ToSharedString, VecModel};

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

        ImportCsvController::bind(&window, &service);
        csv_state.invoke_import_transactions();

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

        ImportCsvController::bind(&window, &service);
        csv_state.invoke_import_transactions();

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

        ImportCsvController::bind(&window, &service);
        csv_state.invoke_import_transactions();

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

        ImportCsvController::bind(&window, &service);
        csv_state.invoke_import_transactions();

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

        ImportCsvController::bind(&window, &service);
        csv_state.invoke_import_transactions();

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

        ImportCsvController::bind(&window, &service);
        csv_state.invoke_import_transactions();

        assert!(service.fetch_transactions()?.is_empty());
        Ok(())
    }

    #[test]
    fn read_empty_csv_does_nothing() -> crate::Result<()> {
        i_slint_backend_testing::init_no_event_loop();
        let window = MainWindow::new().unwrap();
        let service = Service::open_in_memory()?;
        let csv_state = window.global::<ImportCsvState>();
        ImportCsvController::bind(&window, &service);
        csv_state.invoke_read_csv(DataTransfer::default());
        assert_eq!(csv_state.get_records().iter().len(), 0);
        Ok(())
    }
}
