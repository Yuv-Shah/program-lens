mod backend;

use eframe::egui;
use std::{sync::mpsc::Receiver, time::Duration};

struct MonitorApp {
    receiver: Receiver<Result<backend::SystemSnapshot, String>>,
    snapshot: Option<backend::SystemSnapshot>,
    search: String,
    paused: bool,
    error: Option<String>,
    sort_by: backend::ProcessSort,
}

impl MonitorApp {
    fn new() -> Self {
        Self {
            receiver: backend::start_polling(Duration::from_secs(1)),
            snapshot: None,
            search: String::new(),
            paused: false,
            error: None,
            sort_by: backend::ProcessSort::CpuDescending,
        }
    }
}

impl eframe::App for MonitorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // try_recv checks for updates without waiting for the polling thread.
        while let Ok(result) = self.receiver.try_recv() {
            if !self.paused {
                match result {
                    Ok(mut snapshot) => {
                        backend::sort_processes(&mut snapshot.processes, self.sort_by);
                        self.snapshot = Some(snapshot);
                    }
                    Err(error) => self.error = Some(error),
                }
            }
        }

        ui.horizontal(|ui| {
            ui.label("Search:");
            ui.text_edit_singleline(&mut self.search);

            if ui
                .button(if self.paused { "Resume" } else { "Pause" })
                .clicked()
            {
                self.paused = !self.paused;
            }

            if let Some(snapshot) = &self.snapshot {
                ui.label(format!("CPU: {:.1}%", snapshot.total_cpu_percent));
                ui.label(format!(
                    "RAM: {} / {}",
                    backend::format_bytes(snapshot.memory_used_bytes),
                    backend::format_bytes(snapshot.memory_total_bytes),
                ));
            } else {
                ui.label("Reading system data...");
            }
        });

        ui.separator();
        let mut new_sort = None;
        if let Some(error) = &self.error {
            ui.label(format!("Could not read system information: {error}"));
        } else if let Some(snapshot) = &self.snapshot {
            let processes = backend::filter_processes(&snapshot.processes, &self.search);
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("process_table")
                    .striped(true)
                    .show(ui, |ui| {
                        if ui.button("PID").clicked() {
                            new_sort = Some(backend::ProcessSort::PidAscending);
                        }
                        if ui.button("Name").clicked() {
                            new_sort = Some(backend::ProcessSort::NameAscending);
                        }
                        if ui.button("CPU %").clicked() {
                            new_sort = Some(backend::ProcessSort::CpuDescending);
                        }
                        if ui.button("RAM").clicked() {
                            new_sort = Some(backend::ProcessSort::MemoryDescending);
                        }
                        ui.end_row();

                        for process in processes {
                            ui.label(process.pid.to_string());
                            ui.label(&process.name);
                            ui.label(format!("{:.1}%", process.cpu_percent));
                            ui.label(backend::format_bytes(process.memory_bytes));
                            ui.end_row();
                        }
                    });
            });
        }

        if let Some(sort_by) = new_sort {
            self.sort_by = sort_by;
            if let Some(snapshot) = &mut self.snapshot {
                backend::sort_processes(&mut snapshot.processes, sort_by);
            }
        }

        ui.ctx().request_repaint_after(Duration::from_millis(250));
    }
}

fn main() -> Result<(), eframe::Error> {
    eframe::run_native(
        "System Monitor",
        eframe::NativeOptions::default(),
        Box::new(|_creation_context| Ok(Box::new(MonitorApp::new()))),
    )
}
