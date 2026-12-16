Building Mukwa From Source
==========================

To get started, clone the source code.

.. code-block:: bash

    git clone https://github.com/snubwoody/mukwa.git

You will need to install the `Rust`_ programming language to build Mukwa. On Windows install
Rust using ``rustup-init.exe`` from the Rust website. You may need to install
the `Visual Studio C++ Build tools`_ as well. On Linux, macOS or Windows Subsystem for Linux you can
run the following command to install Rust.

.. code-block::  bash

    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

.. _Rust: https://rust-lang.org/
.. _Visual Studio C++ Build tools: https://visualstudio.microsoft.com/downloads/

Mukwa uses Rust's nightly channel to speed up compile times. The nightly version is pinned in the ``rust-toolchain.toml``. Running
``cargo build`` should automatically install it if it is missing.

Linux Dependencies
------------------

If you are on Linux you will need to install the following dependencies as well.

.. code-block:: bash

    sudo apt install libx11-xcb-dev \
        xinput \
        libxcursor-dev \
        zenity \
        libxkbcommon-x11-dev \
        libfontconfig1-dev \
        pkg-config \
        libx11-dev \
        mold \
        clang

Building
--------

Now you can build Mukwa by running

.. code-block:: bash

    cargo build --bin mukwa --release

The mukwa.exe/mukwa binary will be in the target/release directory.
