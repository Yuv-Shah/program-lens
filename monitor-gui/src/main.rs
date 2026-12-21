fn main() {
    let snapshot = match monitor_core::read_system_totals() {
        Ok(snapshot) => snapshot,
        Err(error) => {
            eprintln!("Could not read system information: {error}");
            return;
        }
    };
    
    let memory_percent = monitor_core::percentage(
        snapshot.memory_used_bytes,
        snapshot.memory_total_bytes,
    );

    println!("CPU: {:.1}%", snapshot.total_cpu_percent);
    println!(
        "RAM: {} / {}",
        monitor_core::format_bytes(snapshot.memory_used_bytes),
        monitor_core::format_bytes(snapshot.memory_total_bytes),
    );

    if let Some(percent) = memory_percent {
        println!("RAM used: {:.1}%", percent);
    } else {
        println!("RAM used: unavailable");
    }
}
