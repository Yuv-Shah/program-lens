use std::{
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Debug, Clone)]
pub struct SystemSnapshot {
    pub total_cpu_percent: f64,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub processes: Vec<ProcessRow>,
}

#[derive(Debug, Clone)]
pub struct ProcessRow {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f64,
    pub memory_bytes: u64,
}

#[derive(Debug, Clone, Copy)]
pub enum ProcessSort {
    CpuDescending,
    MemoryDescending,
    NameAscending,
    PidAscending,
}

pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;

    let value = bytes as f64;
    if value >= GIB {
        format!("{:.1} GiB", value / GIB)
    } else if value >= MIB {
        format!("{:.1} MiB", value / MIB)
    } else if value >= KIB {
        format!("{:.1} KiB", value / KIB)
    } else {
        format!("{bytes} B")
    }
}

pub fn filter_processes<'a>(processes: &'a [ProcessRow], query: &str) -> Vec<&'a ProcessRow> {
    let query = query.to_lowercase();
    let mut matches = Vec::new();

    for process in processes {
        if process.name.to_lowercase().contains(&query) {
            matches.push(process);
        }
    }

    matches
}

pub fn sort_processes(processes: &mut [ProcessRow], sort_by: ProcessSort) {
    match sort_by {
        ProcessSort::CpuDescending => {
            processes.sort_by(|a, b| b.cpu_percent.total_cmp(&a.cpu_percent))
        }
        ProcessSort::MemoryDescending => {
            processes.sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes))
        }
        ProcessSort::NameAscending => processes.sort_by_key(|process| process.name.to_lowercase()),
        ProcessSort::PidAscending => processes.sort_by_key(|process| process.pid),
    }
}

fn refresh_snapshot(system: &mut System) -> SystemSnapshot {
    system.refresh_memory();
    system.refresh_cpu_usage();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cpu().with_memory(),
    );

    let mut processes = Vec::new();
    for (pid, process) in system.processes() {
        processes.push(ProcessRow {
            pid: pid.as_u32(),
            name: process.name().to_string_lossy().into_owned(),
            cpu_percent: f64::from(process.cpu_usage()),
            memory_bytes: process.memory(),
        });
    }

    SystemSnapshot {
        total_cpu_percent: f64::from(system.global_cpu_usage()),
        memory_used_bytes: system.used_memory(),
        memory_total_bytes: system.total_memory(),
        processes,
    }
}

pub fn start_polling(interval: Duration) -> Receiver<Result<SystemSnapshot, String>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut system = match System::new() {
            Ok(system) => system,
            Err(error) => {
                let _ = sender.send(Err(error.to_string()));
                return;
            }
        };

        refresh_snapshot(&mut system);
        thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);

        loop {
            let snapshot = refresh_snapshot(&mut system);
            if sender.send(Ok(snapshot)).is_err() {
                break;
            }
            thread::sleep(interval);
        }
    });

    receiver
}
