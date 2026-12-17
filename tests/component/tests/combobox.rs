// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use i_slint_backend_testing::{AccessibleRole, ElementRoot};
use mukwa::testing::ElementHandleExt;
use slint::{SharedString, platform::Key};

include!(concat!(env!("OUT_DIR"), "/combobox.rs"));

#[test]
fn component_functions() {
    i_slint_backend_testing::init_no_event_loop();
    let instance = TestCase::new().unwrap();
    assert_eq!(instance.get_combobox_b_current_index(), 1);
    assert_eq!(instance.get_combobox_b_selected_index(), -1);

    instance.invoke_b_move_selection_down();
    assert_eq!(instance.get_combobox_b_selected_index(), 0);

    instance.invoke_b_move_selection_down();
    assert_eq!(instance.get_combobox_b_selected_index(), 2);

    instance.invoke_b_move_selection_up();
    assert_eq!(instance.get_combobox_b_selected_index(), 0);
    assert_eq!(instance.get_combobox_current_index(), -1);

    instance.invoke_move_selection_down();
    assert_eq!(instance.get_combobox_selected_index(), 1);

    instance.invoke_move_selection_down();
    assert_eq!(instance.get_combobox_selected_index(), 1);

    instance.invoke_move_selection_up();
    assert_eq!(instance.get_combobox_selected_index(), 0);

    instance.invoke_move_selection_up();
    assert_eq!(instance.get_combobox_selected_index(), 0);

    instance.invoke_select(1);
    assert_eq!(instance.get_combobox_selected_index(), 1);
}

#[test]
fn accessibility() {
    i_slint_backend_testing::init_no_event_loop();
    let instance = TestCase::new().unwrap();
    let root_element = instance.root_element();
    let combobox = root_element.find_by_id("TestCase::combobox");
    assert_eq!(
        combobox.accessible_role().unwrap(),
        AccessibleRole::Combobox
    );
    assert!(!combobox.accessible_expanded().unwrap());
    assert!(combobox.accessible_expandable().unwrap());

    combobox.invoke_accessible_expand_action();
    assert!(combobox.accessible_expanded().unwrap());
}

#[test]
fn keyboard_navigation() {
    i_slint_backend_testing::init_no_event_loop();
    let instance = TestCase::new().unwrap();
    let root_element = instance.root_element();
    let combobox = root_element.find_by_id("TestCase::combobox");

    instance.invoke_open();
    assert_eq!(instance.get_combobox_selected_index(), 0);

    i_slint_backend_testing::send_keyboard_string_sequence(
        &instance,
        &SharedString::from(Key::DownArrow),
    );
    assert_eq!(instance.get_combobox_selected_index(), 1);

    i_slint_backend_testing::send_keyboard_string_sequence(
        &instance,
        &SharedString::from(Key::UpArrow),
    );
    assert_eq!(instance.get_combobox_selected_index(), 0);

    assert_eq!(instance.get_selected_value(), "");
    i_slint_backend_testing::send_keyboard_string_sequence(
        &instance,
        &SharedString::from(Key::Return),
    );
    assert_eq!(instance.get_selected_value(), "bread");
    assert!(!combobox.accessible_expanded().unwrap());
}

#[test]
fn select_out_of_bounds() {
    i_slint_backend_testing::init_no_event_loop();
    let instance = TestCase::new().unwrap();
    instance.invoke_select(-5);
    assert_eq!(instance.get_combobox_selected_index(), 0);
    instance.invoke_select(-1);
    assert_eq!(instance.get_combobox_selected_index(), 0);

    instance.invoke_select(9999);
    assert_eq!(instance.get_combobox_selected_index(), 1);
}

#[test]
fn no_item_selected() {
    i_slint_backend_testing::init_no_event_loop();
    let instance = TestCase::new().unwrap();
    assert_eq!(instance.get_combobox_current_index(), -1);
    let root_element = instance.root_element();
    let combobox = root_element.find_by_id("TestCase::combobox");
    combobox.invoke_accessible_expand_action();
    assert!(
        root_element
            .query_descendants()
            .match_accessible_label("Change selection")
            .find_first()
            .is_none()
    );
    assert!(
        root_element
            .query_descendants()
            .match_accessible_label("Select an item")
            .find_first()
            .is_some()
    );
}
