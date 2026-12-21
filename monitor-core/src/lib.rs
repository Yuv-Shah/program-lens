//! Shared data and polling logic for the system monitor.
#![allow(dead_code)]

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

pub fn percentage(part: u64, total: u64) -> Option<f64> {
    if total == 0 {
        None
    } else {
        Some((part as f64 / total as f64) * 100.0)
    }
}

pub fn read_system_totals() -> Result<SystemSnapshot, sysinfo::Error> {
    use std::{thread, time::Duration};
    use sysinfo::System;

    let mut system = System::new()?;
    system.refresh_memory();
    system.refresh_cpu_usage();

    thread::sleep(Duration::from(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL));
    system.refresh_cpu_usage();

    Ok(SystemSnapshot {
        total_cpu_percent: f64::from(system.global_cpu_usage()),
        memory_used_bytes: system.used_memory(),
        memory_total_bytes: system.total_memory(),
        processes: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::{format_bytes, percentage};

    #[test]
    fn formats_bytes_in_readable_units() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1536), "1.5 KiB");
        assert_eq!(format_bytes(2 * 1024 * 1024), "2.0 MiB");
    }

    #[test]
    fn calculates_percentage_and_handles_zero_total() {
        assert_eq!(percentage(1, 4), Some(25.0));
        assert_eq!(percentage(5, 0), None);
    }
}

