/// Extracts all signed integers from a string (e.g. "x=-5, y=10" -> [-5, 10])
pub fn extract_integers(input: &str) -> Vec<i64> {
    input
        .split(|c: char| !c.is_ascii_digit() && c != '-')
        .filter_map(|s| s.parse::<i64>().ok())
        .collect()
}
