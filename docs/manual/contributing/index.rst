Contributing to Mukwa
=====================

This document serves as a guide for anyone that wants to help with existing issues in Mukwa or develop features
of their own. Help is always appreciated!

Development Workflow
--------------------

While developing please remember to run `cargo clippy` and `cargo fmt`.

Submitting a Pull Request
-------------------------

Pull Requests are usually squashed into the main branch, though some Pull Requests may be rebased if there are multiple
clean, atomic commits that we want to keep in the history.

Project Structure
-----------------
Below is an outline of all the crates in Mukwa.

.. code-block:: text

   mukwa/
   ├── Cargo.toml
   ├── crates/
   │   └── core/
   │   └── macros/
   │   └── mukwa/
   │   └── utils/
   └── tests/
       └── component/
       └── prop/

*  ``crates/core``: Contains core application code that can used by all crates.
*  ``crates/mukwa``: Contains the application code and binary.
*  ``crates/macros``: Contains macros for code generation.
*  ``crates/utils``: Helper commands to make development easier.
*  ``tests/component``: Component tests that test pure `.slint` files.
*  ``tests/prop``: Simulation testing.

The main code of the project is contained in the `main` and `core` folders, it is unlikely you will need
to touch the code of the other crates.

Testing
-------
There are four kinds of tests in Mukwa:

* Unit tests: Regular Rust tests.
* UI tests: Tests that verify functionality by controlling the app from the user interface.
* Component tests: Tests that test functionality in `.slint` files. All component tests are in the
  ``tests/component`` directory.
* Simulation tests: A simulator performs a random series of action with random inputs and verifies
  that the app still works.

It is recommended to read other UI tests in order to get familiar with them.

Running Tests
+++++++++++++

To run all the unit, UI and component tests the standard Cargo testing command can be run, i.e.

.. code-block:: bash

   cargo test

To test a specific crate use the ``-p``/``--package`` option, e.g. ``cargo test -p mukwa-core``.

The simulation can be run with the command

.. code-block:: bash

   cargo run --bin simulacrum

Testing Checklist
+++++++++++++++++

Before submitting a pull request ensure:

* All existing tests pass (cargo test)
* New functionality has appropriate test coverage
* Tests follow best practices (minimise mocking, descriptive names)
* UI tests pass if UI changes were made

.. toctree::
   :maxdepth: 2

   building-from-source
