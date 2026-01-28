use std::env;
use std::fs;
use std::io;
use std::path::Path;
use std::time::SystemTime;

// ANSI color codes
const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";

const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const BLUE: &str = "\x1b[34m";
const MAGENTA: &str = "\x1b[35m";
const CYAN: &str = "\x1b[36m";
const WHITE: &str = "\x1b[37m";

// Tree drawing characters
const TREE_BRANCH: &str = "├── ";
const TREE_LAST: &str = "└── ";
const TREE_VERTICAL: &str = "│   ";
const TREE_SPACE: &str = "    ";

struct Config {
    path: String,
    recursive: bool,
    show_sizes: bool,
    show_time: bool,
    extension_filter: Vec<String>,
    sort_by: SortBy,
    simple_list: bool,
}

#[derive(Clone, Copy)]
enum SortBy {
    Name,
    Size,
    Time,
}

struct FileEntry {
    name: String,
    is_dir: bool,
    size: u64,
    modified: Option<SystemTime>,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    match parse_args(&args) {
        Ok(config) => {
            if let Err(e) = run(&config) {
                eprintln!("{}{}Error:{} {}", BOLD, RED, RESET, e);
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("{}{}Error:{} {}", BOLD, RED, RESET, e);
            std::process::exit(1);
        }
    }
}

fn parse_args(args: &[String]) -> Result<Config, String> {
    let mut config = Config {
        path: String::from("."),
        recursive: false,
        show_sizes: false,
        show_time: false,
        extension_filter: Vec::new(),
        sort_by: SortBy::Name,
        simple_list: false,
    };

    let mut i = 1;
    let mut path_set = false;
    
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            "-r" | "--recursive" => {
                config.recursive = true;
            }
            "-s" | "--sizes" => {
                config.show_sizes = true;
            }
            "-t" | "--time" => {
                config.show_time = true;
            }
            "-l" | "--list" => {
                config.simple_list = true;
            }
            "-e" | "--ext" => {
                i += 1;
                // Collect all following arguments until we hit another flag or end
                while i < args.len() {
                    let arg = &args[i];
                    // Stop if we hit another option
                    if arg.starts_with('-') {
                        i -= 1; // Back up so the outer loop can process this flag
                        break;
                    }
                    // Check if this looks like a path (contains / or \ or is . or ..)
                    if arg.contains('/') || arg.contains('\\') || arg == "." || arg == ".." {
                        // This is the path, not an extension
                        config.path = arg.clone();
                        path_set = true;
                        break;
                    }
                    // Otherwise treat it as an extension
                    config.extension_filter.push(arg.to_lowercase());
                    i += 1;
                }
            }
            "--sort" => {
                i += 1;
                if i >= args.len() {
                    return Err("Missing value for --sort".to_string());
                }
                config.sort_by = match args[i].as_str() {
                    "name" => SortBy::Name,
                    "size" => SortBy::Size,
                    "time" => SortBy::Time,
                    _ => return Err(format!("Invalid sort option: {}", args[i])),
                };
            }
            arg if arg.starts_with('-') => {
                return Err(format!("Unknown option: {}", arg));
            }
            _ => {
                // If we haven't set the path yet, this is the path
                if !path_set {
                    config.path = args[i].clone();
                    path_set = true;
                }
            }
        }
        i += 1;
    }

    Ok(config)
}

fn print_help() {
    println!();
    // ASCII Art Header - Sam & Otto with heart
    println!("{}{}  ____                     ___       ___  _   _        {}", BOLD, MAGENTA, RESET);
    println!("{}{} / ___|  __ _ _ __ ___    ( _ )     / _ \\| |_| |_ ___  {}", BOLD, MAGENTA, RESET);
    println!("{}{} \\___ \\ / _` | '_ ` _ \\   / _ \\/\\  | | | | __| __/ _ \\ {}", BOLD, MAGENTA, RESET);
    println!("{}{}  ___) | (_| | | | | | | | (_>  <  | |_| | |_| || (_) |{}", BOLD, MAGENTA, RESET);
    println!("{}{} |____/ \\__,_|_| |_| |_|  \\___/\\/   \\___/ \\__|\\__\\___/ {}", BOLD, MAGENTA, RESET);
    println!();
    // Heart centered under &
    println!("{}{}                        .:::.   .:::.{}", BOLD, RED, RESET);
    println!("{}{}                       :::::::.::::::{}", BOLD, RED, RESET);
    println!("{}{}                       ':::::::::::::'{}", BOLD, RED, RESET);
    println!("{}{}                         ':::::::::'  {}", BOLD, RED, RESET);
    println!("{}{}                           ':::::'    {}", BOLD, RED, RESET);
    println!("{}{}                             ':'      {}", BOLD, RED, RESET);
    println!();
    println!("{}{}rustls{} - A colorful directory listing tool", BOLD, GREEN, RESET);
    println!();
    println!("{}{}USAGE:{}", BOLD, WHITE, RESET);
    println!("    {}rustls{} [OPTIONS] [PATH]", CYAN, RESET);
    println!();
    println!("{}{}ARGUMENTS:{}", BOLD, WHITE, RESET);
    println!("    {}[PATH]{}      Directory to list (default: current directory)", YELLOW, RESET);
    println!();
    println!("{}{}OPTIONS:{}", BOLD, WHITE, RESET);
    println!("    {}-h, --help{}             Show this help message", YELLOW, RESET);
    println!("    {}-r, --recursive{}        List files recursively with tree structure", YELLOW, RESET);
    println!("    {}-s, --sizes{}            Show file sizes", YELLOW, RESET);
    println!("    {}-t, --time{}             Show modification time", YELLOW, RESET);
    println!("    {}-l, --list{}             Simple list view (no tree lines)", YELLOW, RESET);
    println!("    {}-e, --ext <EXT>...{}     Filter by extension(s), space-separated", YELLOW, RESET);
    println!("    {}--sort <FIELD>{}         Sort by: {}name{}, {}size{}, or {}time{}", 
             YELLOW, RESET, CYAN, RESET, CYAN, RESET, CYAN, RESET);
    println!();
    println!("{}{}COLORS:{}", BOLD, WHITE, RESET);
    println!("    {}{}■{} Directories (blue, bold)", BOLD, BLUE, RESET);
    println!("    {}■{} Source code (yellow)", YELLOW, RESET);
    println!("    {}■{} Config files (cyan)", CYAN, RESET);
    println!("    {}■{} Documentation (green)", GREEN, RESET);
    println!("    {}{}■{} Executables (red, bold)", BOLD, RED, RESET);
    println!();
    println!("{}{}EXAMPLES:{}", BOLD, WHITE, RESET);
    println!("    {}rustls{}                          List current directory", CYAN, RESET);
    println!("    {}rustls -r{}                       Show tree structure", CYAN, RESET);
    println!("    {}rustls -r -s -t .{}               Tree with sizes and times", CYAN, RESET);
    println!("    {}rustls -e rs toml .{}             Only .rs and .toml files", CYAN, RESET);
    println!("    {}rustls -e rs toml json -r .{}    Multiple extensions, recursive", CYAN, RESET);
    println!("    {}rustls -r --sort size .{}         Tree sorted by size", CYAN, RESET);
    println!();
}

fn run(config: &Config) -> io::Result<()> {
    let path = Path::new(&config.path);
    
    if !path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("Path not found: {}", config.path),
        ));
    }

    if !path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Not a directory: {}", config.path),
        ));
    }

    // Print header
    println!();
    println!("{}{}📂 {}{}", BOLD, BLUE, config.path, RESET);
    
    let (file_count, dir_count, total_size) = if config.simple_list {
        list_simple(path, config, path)?
    } else if config.recursive {
        list_tree(path, config, "", true)?
    } else {
        list_flat(path, config)?
    };

    // Print summary
    println!();
    println!("{}{}Summary:{} {}{}{} file(s), {}{}{} directory(ies)", 
             BOLD, WHITE, RESET,
             GREEN, file_count, RESET,
             BLUE, dir_count, RESET);
    
    if config.show_sizes {
        println!("{}Total size:{} {}{}{}", 
                 DIM, RESET,
                 GREEN, format_size(total_size), RESET);
    }
    println!();

    Ok(())
}

fn list_flat(dir: &Path, config: &Config) -> io::Result<(usize, usize, u64)> {
    let mut entries = collect_entries(dir, config)?;
    sort_entries(&mut entries, config.sort_by);

    let mut file_count = 0;
    let mut dir_count = 0;
    let mut total_size = 0u64;

    let len = entries.len();
    for (i, entry) in entries.iter().enumerate() {
        let is_last = i == len - 1;
        let prefix = if is_last { TREE_LAST } else { TREE_BRANCH };
        
        print_entry(entry, config, prefix);

        if entry.is_dir {
            dir_count += 1;
        } else {
            file_count += 1;
            total_size += entry.size;
        }
    }

    Ok((file_count, dir_count, total_size))
}

fn list_tree(dir: &Path, config: &Config, prefix: &str, is_root: bool) -> io::Result<(usize, usize, u64)> {
    let mut entries = collect_entries(dir, config)?;
    sort_entries(&mut entries, config.sort_by);

    let mut file_count = 0;
    let mut dir_count = 0;
    let mut total_size = 0u64;

    // Filter entries if needed (but keep directories for traversal)
    let filtered_entries: Vec<&FileEntry> = entries.iter()
        .filter(|e| {
            if e.is_dir {
                true // Always show directories in recursive mode
            } else {
                if config.extension_filter.is_empty() {
                    true
                } else {
                    let name_lower = e.name.to_lowercase();
                    config.extension_filter.iter().any(|ext| name_lower.ends_with(&format!(".{}", ext)))
                }
            }
        })
        .collect();

    let len = filtered_entries.len();
    
    for (i, entry) in filtered_entries.iter().enumerate() {
        let is_last = i == len - 1;
        
        let connector = if is_root {
            if is_last { TREE_LAST } else { TREE_BRANCH }
        } else {
            if is_last { TREE_LAST } else { TREE_BRANCH }
        };
        
        let display_prefix = format!("{}{}", prefix, connector);
        print_entry(entry, config, &display_prefix);

        if entry.is_dir {
            dir_count += 1;
            
            // Recurse into subdirectory
            let subdir = dir.join(&entry.name);
            let new_prefix = if is_last {
                format!("{}{}", prefix, TREE_SPACE)
            } else {
                format!("{}{}", prefix, TREE_VERTICAL)
            };
            
            let (sub_files, sub_dirs, sub_size) = list_tree(&subdir, config, &new_prefix, false)?;
            file_count += sub_files;
            dir_count += sub_dirs;
            total_size += sub_size;
        } else {
            file_count += 1;
            total_size += entry.size;
        }
    }

    Ok((file_count, dir_count, total_size))
}

fn collect_entries(dir: &Path, config: &Config) -> io::Result<Vec<FileEntry>> {
    let mut entries = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let metadata = entry.metadata()?;
        let name = entry.file_name().to_string_lossy().to_string();
        
        let file_entry = FileEntry {
            name,
            is_dir: metadata.is_dir(),
            size: metadata.len(),
            modified: metadata.modified().ok(),
        };

        // Apply extension filter only for flat listing (tree handles it differently)
        if !config.recursive && !config.extension_filter.is_empty() {
            if !file_entry.is_dir {
                let name_lower = file_entry.name.to_lowercase();
                let matches = config.extension_filter.iter().any(|ext| name_lower.ends_with(&format!(".{}", ext)));
                if !matches {
                    continue;
                }
            }
        }

        entries.push(file_entry);
    }

    Ok(entries)
}

fn sort_entries(entries: &mut Vec<FileEntry>, sort_by: SortBy) {
    match sort_by {
        SortBy::Name => {
            entries.sort_by(|a, b| {
                match (a.is_dir, b.is_dir) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                }
            });
        }
        SortBy::Size => {
            entries.sort_by(|a, b| {
                match (a.is_dir, b.is_dir) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    _ => b.size.cmp(&a.size),
                }
            });
        }
        SortBy::Time => {
            entries.sort_by(|a, b| {
                match (a.is_dir, b.is_dir) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    _ => b.modified.cmp(&a.modified),
                }
            });
        }
    }
}

fn print_entry(entry: &FileEntry, config: &Config, prefix: &str) {
    // Tree prefix (dimmed)
    print!("{}{}{}", DIM, prefix, RESET);

    // Size (if enabled)
    if config.show_sizes {
        if entry.is_dir {
            print!("{}{:>10}{} ", DIM, "-", RESET);
        } else {
            print!("{}{:>10}{} ", GREEN, format_size(entry.size), RESET);
        }
    }

    // Modification time (if enabled)
    if config.show_time {
        if let Some(time) = entry.modified {
            print!("{}{}{} ", MAGENTA, format_time(time), RESET);
        } else {
            print!("{}{:19}{} ", DIM, "-", RESET);
        }
    }

    // Filename with icon and color based on type
    let name_colored = colorize_name(&entry.name, entry.is_dir);
    println!("{}", name_colored);
}

fn colorize_name(name: &str, is_dir: bool) -> String {
    if is_dir {
        return format!("{}{}📁 {}{}", BOLD, BLUE, name, RESET);
    }

    let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
    
    let color = match ext.as_str() {
        // Source code
        "rs" | "py" | "js" | "ts" | "c" | "cpp" | "h" | "go" | "java" | "rb" | "php" | "swift" | "kt" => YELLOW,
        // Config files
        "toml" | "yaml" | "yml" | "json" | "xml" | "ini" | "cfg" | "conf" => CYAN,
        // Documentation
        "md" | "txt" | "pdf" | "doc" | "docx" | "rst" | "org" => GREEN,
        // Executables
        "exe" | "dll" | "so" | "bin" | "msi" | "bat" | "cmd" | "sh" => {
            return format!("{}{}⚡ {}{}", BOLD, RED, name, RESET);
        }
        // Archives
        "zip" | "tar" | "gz" | "rar" | "7z" => MAGENTA,
        // Images
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "svg" | "ico" => MAGENTA,
        // Others
        _ => WHITE,
    };

    format!("{}📄 {}{}", color, name, RESET)
}

fn format_size(size: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if size >= GB {
        format!("{:.2} GB", size as f64 / GB as f64)
    } else if size >= MB {
        format!("{:.2} MB", size as f64 / MB as f64)
    } else if size >= KB {
        format!("{:.2} KB", size as f64 / KB as f64)
    } else {
        format!("{} B", size)
    }
}

fn format_time(time: SystemTime) -> String {
    match time.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(duration) => {
            let secs = duration.as_secs();
            
            // Convert Unix timestamp to date/time
            let days_since_epoch = secs / 86400;
            let time_of_day = secs % 86400;
            
            let hours = time_of_day / 3600;
            let minutes = (time_of_day % 3600) / 60;
            let seconds = time_of_day % 60;
            
            // Calculate year, month, day
            let (year, month, day) = days_to_ymd(days_since_epoch);
            
            format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", 
                    year, month, day, hours, minutes, seconds)
        }
        Err(_) => String::from("-"),
    }
}

fn days_to_ymd(days: u64) -> (u64, u64, u64) {
    let mut remaining_days = days;
    let mut year = 1970;

    loop {
        let days_in_year = if is_leap_year(year) { 366 } else { 365 };
        if remaining_days < days_in_year {
            break;
        }
        remaining_days -= days_in_year;
        year += 1;
    }

    let days_in_months: [u64; 12] = if is_leap_year(year) {
        [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else {
        [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    };

    let mut month = 1;
    for days_in_month in days_in_months.iter() {
        if remaining_days < *days_in_month {
            break;
        }
        remaining_days -= days_in_month;
        month += 1;
    }

    let day = remaining_days + 1;
    (year, month, day)
}

fn is_leap_year(year: u64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn list_simple(dir: &Path, config: &Config, base_path: &Path) -> io::Result<(usize, usize, u64)> {
    let mut entries = collect_entries(dir, config)?;
    sort_entries(&mut entries, config.sort_by);

    let mut file_count = 0;
    let mut dir_count = 0;
    let mut total_size = 0u64;

    // Filter entries
    let filtered_entries: Vec<&FileEntry> = entries.iter()
        .filter(|e| {
            if e.is_dir {
                true
            } else if config.extension_filter.is_empty() {
                true
            } else {
                let name_lower = e.name.to_lowercase();
                config.extension_filter.iter().any(|ext| name_lower.ends_with(&format!(".{}", ext)))
            }
        })
        .collect();

    for entry in filtered_entries.iter() {
        // Build relative path from base
        let full_path = dir.join(&entry.name);
        let display_path = full_path.strip_prefix(base_path).unwrap_or(&full_path);
        
        // Size (if enabled)
        if config.show_sizes {
            if entry.is_dir {
                print!("{}{:>10}{} ", DIM, "-", RESET);
            } else {
                print!("{}{:>10}{} ", GREEN, format_size(entry.size), RESET);
            }
        }

        // Modification time (if enabled)
        if config.show_time {
            if let Some(time) = entry.modified {
                print!("{}{}{} ", MAGENTA, format_time(time), RESET);
            } else {
                print!("{}{:19}{} ", DIM, "-", RESET);
            }
        }

        // Icon at beginning, path in gray, filename in color
        if entry.is_dir {
            // For directories: icon + gray path + blue folder name
            if let Some(parent) = display_path.parent() {
                let parent_str = parent.display().to_string();
                if !parent_str.is_empty() {
                    println!("{}{}📁{} {}{}\\{}{}{}{}{}", BOLD, BLUE, RESET, DIM, parent_str, RESET, BOLD, BLUE, entry.name, RESET);
                } else {
                    println!("{}{}📁{} {}{}{}{}", BOLD, BLUE, RESET, BOLD, BLUE, entry.name, RESET);
                }
            } else {
                println!("{}{}📁{} {}{}{}{}", BOLD, BLUE, RESET, BOLD, BLUE, entry.name, RESET);
            }
        } else {
            let ext = entry.name.rsplit('.').next().unwrap_or("").to_lowercase();
            let (icon, color) = match ext.as_str() {
                "exe" | "dll" | "so" | "bin" | "msi" | "bat" | "cmd" | "sh" => ("⚡", format!("{}{}", BOLD, RED)),
                "rs" | "py" | "js" | "ts" | "c" | "cpp" | "h" | "go" | "java" | "rb" | "php" => ("📄", YELLOW.to_string()),
                "toml" | "yaml" | "yml" | "json" | "xml" | "ini" | "cfg" | "conf" => ("📄", CYAN.to_string()),
                "md" | "txt" | "pdf" | "doc" | "docx" | "rst" | "org" => ("📄", GREEN.to_string()),
                "zip" | "tar" | "gz" | "rar" | "7z" => ("📄", MAGENTA.to_string()),
                "png" | "jpg" | "jpeg" | "gif" | "bmp" | "svg" | "ico" => ("📄", MAGENTA.to_string()),
                _ => ("📄", WHITE.to_string()),
            };
            
            // For files: icon + gray path + colored filename
            if let Some(parent) = display_path.parent() {
                let parent_str = parent.display().to_string();
                if !parent_str.is_empty() {
                    println!("{}{}{} {}{}\\{}{}{}{}", color, icon, RESET, DIM, parent_str, RESET, color, entry.name, RESET);
                } else {
                    println!("{}{}{} {}{}{}", color, icon, RESET, color, entry.name, RESET);
                }
            } else {
                println!("{}{}{} {}{}{}", color, icon, RESET, color, entry.name, RESET);
            }
        }

        if entry.is_dir {
            dir_count += 1;
            
            // Recurse into subdirectory if recursive is enabled
            if config.recursive {
                let subdir = dir.join(&entry.name);
                let (sub_files, sub_dirs, sub_size) = list_simple(&subdir, config, base_path)?;
                file_count += sub_files;
                dir_count += sub_dirs;
                total_size += sub_size;
            }
        } else {
            file_count += 1;
            total_size += entry.size;
        }
    }

    Ok((file_count, dir_count, total_size))
}
