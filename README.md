<p align="center">
  <img src="assets/app-icon/logo.png" alt="TwinCAN Logo" width="128">
</p>

<h1 align="center">TwinCAN</h1>

<p align="center">
  <strong>A fast, lightweight, and native CAN DBC file comparison and inspection tool built in pure Rust.</strong>
</p>

<p align="center">
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-2024_Edition-black?style=flat-square&logo=rust&logoColor=white" alt="Rust 2024"></a>
  <a href="https://github.com/emilk/egui"><img src="https://img.shields.io/badge/GUI-egui_0.37-blue?style=flat-square" alt="egui"></a>
  <a href="https://en.wikipedia.org/wiki/CAN_bus"><img src="https://img.shields.io/badge/CAN-Bus-green?style=flat-square" alt="CAN Bus"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-orange?style=flat-square" alt="License"></a>
  <img src="https://img.shields.io/badge/Platform-Linux_%7C_Windows_%7C_macOS_%7C_BSD-purple?style=flat-square" alt="Cross-Platform">
</p>

## Overview

**TwinCAN** is a native, hardware-accelerated desktop application designed for automotive engineers, embedded systems developers, and ECU integrators. It enables fast, side-by-side comparison of CAN database (`.dbc`) files, deep signal-level difference inspection, and export of structured diff reports to Excel.

Compiled as a single standalone binary with zero external runtime dependencies.

---

## Key Features

- **Fast Diff Engine**: Compares complex DBC databases with thousands of messages and signals in milliseconds.
- **Native egui GUI**: Responsive desktop interface with built-in Dark and Light themes.
- **Two-Tier Difference Inspector**:
  - **Level 1 (Message Inspector)**: High-level overview of message attribute changes and differing member signals with status badges (`Added`, `Removed`, `Modified`).
  - **Level 2 (Signal Detail Inspector)**: Side-by-side comparison of individual signal fields (Length, Byte Order, Multiplexing, Factor, Offset, Limits, Units, Value Enums, Receivers).
- **Excel (XLSX) Export**: Generates structured multi-sheet reports with indexed summaries, autofilters, and color-coded differences.
- **Search & Filtering**: Real-time filtering across message and signal names, change status, and property values.
- **Drag & Drop**: Load DBC files directly by dragging them onto the application window.

---

## Interface

### Main Comparison View

Side-by-side comparison with color-coded difference indicators.

<p align="center">
  <img src="docs/twincan_diff_captured.png" alt="TwinCAN Dark Theme Diff" width="100%">
</p>

<details>
<summary><b>View in Light Theme</b></summary>
<br>
<p align="center">
  <img src="docs/twincan_light_diff_captured.png" alt="TwinCAN Light Theme Diff" width="100%">
</p>
</details>

---

### Two-Tier Difference Inspector

Double-click any modified row to open an in-depth modal inspection dialog.

| Level 1: Message Inspector | Level 2: Signal Detail Inspector |
| :---: | :---: |
| <img src="docs/app_inspector_msg_dark.png" alt="Message Inspector" width="100%"> | <img src="docs/app_inspector_sig_dark.png" alt="Signal Detail Inspector" width="100%"> |
| *Message-level changes & member signals list* | *Side-by-side signal field comparison* |

<details>
<summary><b>View Inspectors in Light Theme</b></summary>
<br>

| Level 1: Message Inspector (Light) | Level 2: Signal Detail Inspector (Light) |
| :---: | :---: |
| <img src="docs/app_inspector_msg_light.png" alt="Light Message Inspector" width="100%"> | <img src="docs/app_inspector_sig_light.png" alt="Light Signal Inspector" width="100%"> |

</details>

---

## Installation & Usage

### Prerequisites

- [Rust Toolchain](https://www.rust-lang.org/tools/install) (1.85 or later)

### Run from Source

```bash
# Clone the repository
git clone https://github.com/JP-Makers/TwinCAN.git
cd TwinCAN/twincan

# Launch the GUI
cargo run --release

# Compare DBC files directly from the command line:
cargo run --release -- examples/test_sets/base.dbc examples/test_sets/target.dbc
```

### Build Release Binary

```bash
cargo build --release --locked
```

The optimized binary is generated at `target/release/twincan`.

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + Enter` | Run comparison on loaded DBC files |
| `Ctrl + T` | Toggle between Dark and Light themes |
| `Ctrl + E` | Export comparison results to Excel (`.xlsx`) |
| `Double Click` | Open Level 1 (Message) or Level 2 (Signal) Inspector |

---

## Contributing

Contributions, bug reports, and suggestions are welcome. Please submit an issue or pull request on GitHub.

---

## License

This project is licensed under the [MIT License](LICENSE).
