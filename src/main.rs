#![allow(dead_code)]

mod backend;

fn main() {
    let mut snapshot = match backend::read_system_totals() {
        Ok(snapshot) => snapshot,
        Err(error) => {
            eprintln!("Could not read system information: {error}");
            return;
        }
    };

    let query = std::env::args().nth(1).unwrap_or_default();
    backend::sort_processes(&mut snapshot.processes, backend::ProcessSort::CpuDescending);
    let filtered_processes = backend::filter_processes(&snapshot.processes, &query);
    let memory_percent =
        backend::percentage(snapshot.memory_used_bytes, snapshot.memory_total_bytes);

    println!("CPU: {:.1}%", snapshot.total_cpu_percent);
    println!(
        "RAM: {} / {}",
        backend::format_bytes(snapshot.memory_used_bytes),
        backend::format_bytes(snapshot.memory_total_bytes),
    );

    if let Some(percent) = memory_percent {
        println!("RAM used: {:.1}%", percent);
    } else {
        println!("RAM used: unavailable");
    }

    println!("\nPID     NAME                              CPU %     RAM");
    for process in filtered_processes {
        println!(
            "{:<7} {:<32} {:>6.1}%   {}",
            process.pid,
            process.name,
            process.cpu_percent,
            backend::format_bytes(process.memory_bytes),
        );
    }
}
