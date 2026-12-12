// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use i_slint_backend_testing::ElementHandle;

include!(concat!(env!("OUT_DIR"), "/tablecell.rs"));

#[test]
fn test() {
    i_slint_backend_testing::init_no_event_loop();

    let instance = TestCase::new().unwrap();
    let mut result =
        ElementHandle::find_by_element_id(&instance, "TestCase::table-cell-a").collect::<Vec<_>>();
    assert_eq!(result.len(), 1);
    let table_cell_a = result.pop().unwrap();

    let mut result =
        ElementHandle::find_by_element_id(&instance, "TestCase::table-cell-b").collect::<Vec<_>>();
    assert_eq!(result.len(), 1);
    let table_cell_b = result.pop().unwrap();

    let mut result =
        ElementHandle::find_by_element_id(&instance, "TestCase::table-cell-c").collect::<Vec<_>>();
    assert_eq!(result.len(), 1);
    let table_cell_c = result.pop().unwrap();

    table_cell_a.invoke_accessible_default_action();
    assert!(instance.get_a_clicked());
    assert!(instance.get_a_is_editing());

    let origin = table_cell_b.absolute_position();
    let size = table_cell_b.size();
    i_slint_backend_testing::send_mouse_click(
        &instance,
        origin.x + size.width / 2.0,
        origin.y + size.height / 2.0,
    );
    assert!(!instance.get_b_is_editing());
    assert!(!instance.get_b_clicked());

    table_cell_c.invoke_accessible_default_action();
    assert!(!instance.get_c_is_editing());
    assert!(!instance.get_c_clicked());
}
