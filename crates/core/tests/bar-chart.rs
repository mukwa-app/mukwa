// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use mukwa_core::plot::bar::{BarGroup, GroupedBarChart};
use proptest::property_test;
use tiny_skia::{Color, Pixmap};

#[should_panic]
#[test]
fn bar_chart_panics_on_negative_width() {
    GroupedBarChart::new(-0.1, 1.0, vec![]);
}

#[should_panic]
#[test]
fn bar_chart_panics_on_negative_height() {
    GroupedBarChart::new(1.0, -1.0, vec![]);
}

#[test]
fn zero_width_bar_chart() {
    GroupedBarChart::new(0.0, 0.0, vec![]);
}

#[test]
fn bar_chart_with_no_items() {
    let chart = GroupedBarChart::new(400.0, 500.0, vec![]);
    let segments = chart.segments();
    assert!(segments.is_empty());
}

#[test]
fn zero_size_bar_chart_returns_no_items() {
    let items = vec![BarGroup::new(vec![10.0, 50.0]), BarGroup::new(vec![5.0])];
    let chart = GroupedBarChart::new(0.0, 0.0, items);
    let segments = chart.segments();
    assert!(segments.is_empty());
}

#[test]
fn draw_bar_chart() {
    let size = 250.0;
    let groups = vec![BarGroup::from([10.0, 50.0]), BarGroup::from([50.0, 10.0])];
    let chart = GroupedBarChart::new(size, size, groups);

    let mut pixmap = Pixmap::new(size as u32, size as u32).unwrap();
    pixmap.fill(Color::WHITE);
    chart.draw(&mut pixmap);

    pixmap.save_png("temp/bar-chart.png").unwrap();
}
