use std::fs;
use std::path::Path;

// --- Submodules for common AoC patterns ---
pub mod grid;
pub mod parse;

/// Reads an input file for a given day string (e.g. "01") automatically.
/// Checks `inputs/day01.txt` or falls back to `inputs/01.txt`.
pub fn read_input(day: &str) -> String {
    let padded_day = if day.len() == 1 { format!("0{}", day) } else { day.to_string() };
    
    let path_options = [
        format!("inputs/day{}.txt", padded_day),
        format!("inputs/{}.txt", padded_day),
    ];

    for path in &path_options {
        if Path::new(path).exists() {
            return fs::read_to_string(path)
                .unwrap_or_else(|_| panic!("Failed to read file at {}", path));
        }
    }

    panic!(
        "Input file not found. Tried paths: {:?}",
        path_options
    );
}

/// Convenience function to read input directly as non-empty lines.
pub fn read_lines(day: &str) -> Vec<String> {
    read_input(day)
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}