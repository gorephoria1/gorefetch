use sysinfo::System;

fn main() {
    // Subnautica/Alterra Theme Colors
    let cyan = "\x1b[36m";
    let bold = "\x1b[1m";
    let reset = "\x1b[0m";

    // Initialize sysinfo and populate data
    let mut sys = System::new_all();
    sys.refresh_all();

    // 1. Gather System Specs
    let user = std::env::var("USER").unwrap_or_else(|_| "Survivor".to_string());
    let host = System::host_name().unwrap_or_else(|| "Alterra-PDA".to_string());
    let os_name = System::name().unwrap_or_else(|| "Subnautica-OS".to_string());
    let arch = std::env::consts::ARCH;

    let cpu_name = sys.cpus()
        .first()
        .map(|cpu| cpu.brand().trim().to_string())
        .unwrap_or_else(|| "Alterra Bio-Processor".to_string());

    let total_mem = sys.total_memory() / 1_048_576;
    let used_mem = sys.used_memory() / 1_048_576;

    let total_seconds = System::uptime();
    let days = total_seconds / 86400;
    let hours = (total_seconds % 86400) / 3600;
    let minutes = (total_seconds % 3600) / 60;

    let survival_time = if days > 0 {
        format!("{}d {}h {}m", days, hours, minutes)
    } else if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else {
        format!("{}m", minutes)
    };

    // 2. Embed the New Logo (Raw string prevents character escaping issues)
    let logo = r#"       @.
                        @@@.                       
                       @@@@@.                      
                     .@@@@@@@.                     
                    .@@@@@@@@@.                    
                   .%@@@@@@@@@@.                   
                  .#@@@@@@@@@@@@.                  
                  +@@@@@@@@@@@@@@.                 
                 =@@@@@@@@@@@@@@@@.                
                :@@@@@@@@@@@@@@@@@@                
               .@@@@@@@@@.@@@@@@@@@@               
              .@@@@@@@@.....@@@@@@@@@              
            ..@@@@@@@...===:..@@@@@@@%.            
           ..@@@@@@:..=======...@@@@@@#.           
           .@@@@@+..===========...@@@@@*           
          .@@@@@..===============..-@@@@=          
         .@@@@..===================..*@@@-         
        .@@@..+======================..@@@:.       
       .@@..-=========================+..@@.       
      .......................................      
      @@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@..    
   ..@..@%. ... .***#.:***..***-..***:.  -@..@..   
   .@..@@@#.=@. ..@%..@....#@==@@@@==@#.:@=@ .@.   
  .@..@@@@@*=@... @@..@....#@..%@@@ .@%:@@@@@..@.  
  %@@@@.  .@=..........................@.  .+@@@@. 
           .:::::::::::::::::::::::::::.       "#;

    // 3. Build the Right-Hand Info Column
    let info = vec![
        String::new(),
        String::new(),
        String::new(),
        format!("{}{}@{}{}", bold, user, host, reset),
        "-----------------------------".to_string(),
        format!("{}PDA Firmware:{} {} ({})", cyan, reset, os_name, arch),
        format!("{}Survival Time:{} {}", cyan, reset, survival_time),
        format!("{}Processor:{} {}", cyan, reset, cpu_name),
        format!("{}Biomass/RAM:{} {}MB / {}MB", cyan, reset, used_mem, total_mem),
        format!("{}Survival State:{} Oxygen Stable", cyan, reset),
    ];

    // 4. Print Logo and Info Side-by-Side
    let logo_lines: Vec<&str> = logo.lines().collect();
    for (i, logo_line) in logo_lines.iter().enumerate() {
        let info_line = info.get(i).map(|s| s.as_str()).unwrap_or("");
        // Pad every logo line to 52 characters so the right column stays straight
        println!("{}{:<52}{}   {}", cyan, logo_line, reset, info_line);
    }
}

