// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use std::collections::HashMap;

use jiff::civil::Date;
use mukwa_core::{DateExt, Money, YearMonth, map_value, service::Service};
use mukwa_macros::{callback, controller};

use crate::ui::{self, MainWindow};
use slint::{ModelRc, SharedString, ToSharedString, VecModel};

pub fn bind(window: &MainWindow, service: &Service) {
    NetWorthController::bind(window, service);
}

#[derive(Clone)]
struct NetWorthController {
    service: Service,
}

#[controller(ui::NetWorthController<'a>)]
impl NetWorthController {
    fn bind(window: &MainWindow, service: &Service) -> NetWorthController {
        let controller = NetWorthController {
            service: service.clone(),
        };
        controller.register_callbacks(window);
        controller
    }

    #[callback]
    fn vertical_labels(&self, height: f32, date: Date) -> anyhow::Result<ModelRc<SharedString>> {
        if height <= 0.0 {
            return anyhow::Ok(ModelRc::default());
        }

        let net_worth = aggregate_net_worth(&self.service, date.year())?;
        let max_value = net_worth
            .iter()
            .map(|i| i.assets.max(i.assets))
            .max()
            .unwrap_or_default();
        let step = max_value.inner() / 10;
        let labels: Vec<_> = (0..10)
            .map(|i| Money::from_scaled(i * step).to_shared_string())
            .rev()
            .collect();
        anyhow::Ok(ModelRc::new(VecModel::from(labels)))
    }

    #[callback]
    fn bar_groups(&self, height: f32, date: Date) -> anyhow::Result<ModelRc<ui::BarGroupData>> {
        let net_worth = aggregate_net_worth(&self.service, date.year())?;
        let max_value: f32 = net_worth
            .iter()
            .map(|i| i.assets.max(i.assets))
            .max()
            .unwrap_or_default()
            .inner() as f32;
        let input_range = [0.0, max_value];
        let output_range = [0.0, height];
        let mut values = vec![];
        for item in net_worth {
            let assets = map_value(item.assets.inner() as f32, input_range, output_range);
            let debts = map_value(item.debts.inner() as f32, input_range, output_range);
            let date = jiff::civil::date(item.date.year(), item.date.month(), 1);
            let label = date.strftime("%m/%Y");
            let group = ui::BarGroupData {
                assets,
                debts,
                label: label.to_shared_string(),
            };
            values.push(group);
        }
        anyhow::Ok(ModelRc::new(VecModel::from(values)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct NetWorth {
    date: YearMonth,
    assets: Money,
    debts: Money,
}

/// Returns the total assets and debts per month for a given year.
fn aggregate_net_worth(service: &Service, year: i16) -> anyhow::Result<Vec<NetWorth>> {
    assert!((-9999..=9999).contains(&year));
    // TODO:
    // - group by year
    // - include credit expenses in debts and negative cash account balances
    // - include positive credit balances in assets?
    // - split into functions
    // - test that the whole month is included
    // - start at the first transaction date and stop at the last date

    let accounts = service.fetch_accounts()?;
    let mut transactions = service.fetch_transactions()?;
    if transactions.is_empty() || accounts.is_empty() {
        return anyhow::Ok(Vec::new());
    }

    transactions.sort_by_key(|t| t.date);
    let start_date = transactions[0].date;
    let end_date = transactions.last().unwrap().date;

    let mut assets: HashMap<YearMonth, Money> = HashMap::new();
    let mut debts: HashMap<YearMonth, Money> = HashMap::new();

    for month in start_date.month()..=end_date.month() {
        let date = jiff::civil::date(year, month, 1).last_of_month();
        for account in &accounts {
            let balance = service.account_balance(account.id, date)?;
            // TODO: what about positive balances on credit accounts
            if balance > Money::ZERO {
                assets.insert(date.year_month(), balance);
            } else {
                debts.insert(date.year_month(), balance.abs());
            }
        }
    }

    let mut net_worth: Vec<NetWorth> = vec![];
    for month in start_date.month()..=end_date.month() {
        let year_month = YearMonth::constant(year, month);
        net_worth.push(NetWorth {
            date: year_month,
            assets: assets.get(&year_month).copied().unwrap_or_default(),
            debts: debts.get(&year_month).copied().unwrap_or_default(),
        });
    }
    anyhow::Ok(net_worth)
}
