//! Logika murni, bisa dites di PC.
pub fn ram(meminfo: &str) -> Option<(u64, u64)> {
    let get = |k: &str| meminfo.lines().find_map(|l| l.strip_prefix(k)?.split_whitespace().next()?.parse::<u64>().ok());
    Some((get("MemTotal:")? / 1024, get("MemAvailable:")? / 1024))
}
/// Suhu baterai dalam persepuluh derajat Celsius.
pub fn heat(t: i32) -> &'static str {
    match t { i32::MIN..=379 => "Normal", 380..=419 => "Hangat", 420..=449 => "Panas", _ => "Kritis" }
}
pub fn clock(s: u32) -> String { format!("{:02}:{:02}", s / 60, s % 60) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parses_ram() {
        assert_eq!(ram("MemTotal: 4096000 kB\nMemAvailable: 1024000 kB\n"), Some((4000, 1000)));
        assert_eq!(ram(""), None);
    }
    #[test] fn categories() { assert_eq!((heat(379), heat(380), heat(420), heat(450)), ("Normal", "Hangat", "Panas", "Kritis")); }
    #[test] fn formats() { assert_eq!(clock(1500), "25:00"); }
}
