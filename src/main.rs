use std::time::Duration;
use sysinfo::{System, Gpus};
use colored::{ColoredString, Colorize};

fn main() {
    let Ok(mut sys) = System::new_all() else { return };
    let Ok(mut gpus) = Gpus::new_with_refreshed_list() else { return };

    sys.refresh_cpu_usage();
    std::thread::sleep(Duration::from_millis(1000));

    loop {
        print!("\x1B[2J\x1B[1;1H");
        println!("{}", format!("┌─── System Monitor [{} {}] ──────────────────┐", 
            System::name().unwrap_or_default(), 
            System::os_version().unwrap_or_default()
        ).blue().bold());
        println!();

        sys.refresh_cpu_usage();
        sys.refresh_memory();
        gpus.refresh(false);

        let cpu_pct = sys.global_cpu_usage();
        let used_gb = sys.used_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
        let total_gb = sys.total_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
        let ram_pct = (used_gb / total_gb * 100.0) as f32;
        println!(
            "{:<12} {:>5} {} | {}",
            "CPU:".bold(),
            format!("{:.1}", cpu_pct).cyan(),
            format!("{:<13}", "%").cyan(),
            render_bar(cpu_pct, 20)
        );

        println!(
            "{:<12} {:>5} {} {:>5} {} | {}",
            "RAM:".bold(),
            format!("{:.2}", used_gb).yellow(),
            "GB /".white(),
            format!("{:.2}", total_gb).cyan(),
            "GB".white(),
            render_bar(ram_pct, 20)
        );

        for gpu in &gpus {
            let gpu_pct = gpu.usage().unwrap_or(0.0);
            let model = gpu.model().unwrap_or("GPU");
            let name = if model.len() > 10 { &model[..10] } else { model };
            
            println!(
                "{:<12} {:>5} {} | {}",
                format!("{}:", name).bold(),
                format!("{:.1}", gpu_pct).magenta(),
                format!("{:<13}", "%").magenta(),
                render_bar(gpu_pct, 20)
            );
        }

        println!("\n{}", "└─────────────────────────────────────────────────────────────┘".blue().bold());
        std::thread::sleep(Duration::from_millis(1000));
    }
}

fn render_bar(pct: f32, width: usize) -> ColoredString {
    let filled = ((pct / 100.0) * width as f32).round().clamp(0.0, width as f32) as usize;
    let mut bar = String::new();
    
    for i in 0..width {
        if i < filled {
            bar.push('█');
        } else {
            bar.push('░');
        }
    }
    
    if pct >= 80.0 {
        bar.red()
    } else if pct >= 50.0 {
        bar.yellow()
    } else {
        bar.green()
    }
}