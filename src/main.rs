use std::env;
use std::fs;
use std::path::Path;
use sysinfo::System;

const DEFAULT_LOGO: &str = r#"
                          @@@@@@@@@
                       @@@@@@@@@@@@@
                 @@@@@@@@@@@@@@ @@@@
               @@@@@@@@@@@@@@@@@@
              @@@@@@@@@@@@@@@@@
            @@@@@@@@@@@@@@@@@@
          @@@@@@@@@@@@@@@  @@@
         @@@@@@@@@@@@@ @@@@
      @@@@@@@@@@@@@@@@@
       @@@@@@@@@@@  @@
        @@@@ @@ @@
       @@@@@@@@@@@
        @@@ @@@@@@
         @@@@@@@@@@
          @@@@@@@@@@
             @@@@@  "#;

fn assets_dir() -> &'static Path {
    let local = Path::new("assets");
    if local.exists() {
        local
    } else {
        Path::new("/usr/local/share/gorefetch/assets")
    }
}

fn list_logos() {
    let dir = assets_dir();
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Failed to read '{}': {}", dir.display(), e);
            std::process::exit(1);
        }
    };

    println!("Available logos in {}:", dir.display());
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("txt") {
                path.file_stem()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_string())
            } else {
                None
            }
        })
        .collect();

    names.sort();
    for name in names {
        println!("  {}", name);
    }
}

fn load_logo(name: &str) -> String {
    let path = assets_dir().join(format!("{}.txt", name));
    match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(_) => {
            eprintln!(
                "Logo '{}' not found at {}. Run with --list-logos.",
                name,
                path.display()
            );
            std::process::exit(1);
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut selected_logo: Option<&str> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--list-logos" => {
                list_logos();
                return;
            }
            "--logo" => {
                if let Some(name) = args.get(i + 1) {
                    selected_logo = Some(name.as_str());
                    i += 1;
                } else {
                    eprintln!("Error: --logo requires a name");
                    std::process::exit(1);
                }
            }
            _ => {}
        }
        i += 1;
    }

    // GoreBox Theme Colors
    let blood_red = "\x1b[38;2;138;3;3m"; // Deep blood red (use "\x1b[31m" for standard red)
    let bold = "\x1b[1m";
    let reset = "\x1b[0m";

    // Initialize sysinfo and populate data
    let mut sys = System::new_all();
    sys.refresh_all();

    // 1. Gather System Specs
    let user = env::var("USER").unwrap_or_else(|_| "Phil Timsky".to_string());
    let host = System::host_name().unwrap_or_else(|| "Rcv2".to_string());
    let os_name = System::name().unwrap_or_else(|| "RcOS".to_string());
    let arch = env::consts::ARCH;

    let cpu_name = sys
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim())
        .filter(|brand| !brand.is_empty())
        .unwrap_or("Reality Crusher Steele-Processor")
        .to_string();

    let total_mem = sys.total_memory() / 1_048_576;
    let used_mem = sys.used_memory() / 1_048_576;

    let total_seconds = System::uptime();
    let days = total_seconds / 86400;
    let hours = (total_seconds % 86400) / 3600;
    let minutes = (total_seconds % 3600) / 60;

    let up_time = if days > 0 {
        format!("{}d {}h {}m", days, hours, minutes)
    } else if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else {
        format!("{}m", minutes)
    };

    // 2. Load Selected Logo (or fall back to the built-in default)
    let logo = match selected_logo {
        Some(name) => load_logo(name),
        None => DEFAULT_LOGO.to_string(),
    };

    // 3. Build the Right-Hand Info Column
    let info = vec![
        String::new(),
        String::new(),
        String::new(),
        format!("{}{}@{}{}", bold, user, host, reset),
        "-----------------------------".to_string(),
        format!(
            "{}Reality Crusher Version 2 Firmware:{} {} ({})",
            blood_red, reset, os_name, arch
        ),
        format!("{}Up Time:{} {}", blood_red, reset, up_time),
        format!("{}Processor:{} {}", blood_red, reset, cpu_name),
        format!(
            "{}Spawn Rate/RAM:{} {}MB / {}MB",
            blood_red, reset, used_mem, total_mem
        ),
        format!("{}Selected entity/goredoll type:{} Maniac", blood_red, reset),
    ];

    // 4. Print Logo and Info Side-by-Side with dynamic padding
    let logo_lines: Vec<&str> = logo.trim_matches('\n').lines().collect();
    let max_width = logo_lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);
    let gap = 4;
    let rows = logo_lines.len().max(info.len());

    for row in 0..rows {
        let logo_line = logo_lines.get(row).copied().unwrap_or("");
        let pad = max_width - logo_line.chars().count() + gap;
        let info_line = info.get(row).map(|s| s.as_str()).unwrap_or("");
        println!(
            "{}{}{}{}{}",
            blood_red,
            logo_line,
            reset,
            " ".repeat(pad),
            info_line
        );
    }
}
