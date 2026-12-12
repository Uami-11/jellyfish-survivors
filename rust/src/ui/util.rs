pub fn format_elapsed_time(seconds: f64) -> String {
    let total_seconds = seconds.max(0.0).floor() as i32;
    format!("{:02}:{:02}", total_seconds / 60, total_seconds % 60)
}
