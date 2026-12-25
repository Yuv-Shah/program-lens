# Program Lens

A small Rust desktop system and process monitor for Windows. It uses `sysinfo` to read CPU and memory usage, and `eframe`/`egui` for the interface.

## Features

- Total CPU and RAM readings
- Per-process CPU and RAM readings
- Search by process name
- Sort by PID, name, CPU, or RAM by clicking a table heading
- Pause and resume displayed readings
- Background polling so the interface stays responsive

## Run

Install Rust, open PowerShell in this folder, then run:

```powershell
cargo run
```

The first run compiles the dependencies and may take a while. In the app, type in the search box to filter process names. Click a column heading to sort the table. Pause holds the displayed readings; Resume shows fresh readings again.

## Project files

- `src/main.rs` contains the `egui` app and window controls.
- `src/backend.rs` contains the data structures, `sysinfo` polling, and process sorting and filtering.
- `Cargo.toml` lists the package dependencies.
