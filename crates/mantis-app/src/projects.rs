//! What a project is called and when it was last worked on, as the sidebar shows them.
//! The projects themselves are in the store.

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// Where project folders made by earlier builds are, and where exported packages are written.
pub fn home() -> PathBuf {
    mantis_core::paths::projects_home()
}

/// A name that can be a folder's: no separators or control characters, at most 48 characters,
/// which is as much of a first message as names a project.
pub fn safe_title(text: &str) -> String {
    let flat: String = text.chars().map(|c| if c.is_control() || matches!(c, '/' | ':' | '\\') { ' ' } else { c }).collect();
    let words = flat.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut cut: String = words.chars().take(48).collect();
    // A name that had to be cut ends on a whole word.
    if cut.len() < words.len()
        && !words[cut.len()..].starts_with(' ')
        && let Some(space) = cut.rfind(' ')
    {
        cut.truncate(space);
    }
    cut.trim().trim_matches('.').trim().to_string()
}

/// Days since the epoch in this machine's time zone, and the date's (year, month, day).
#[cfg(unix)]
fn local_day(at: SystemTime) -> (i64, i32, u32, u32) {
    let secs = at.duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs() as libc::time_t).unwrap_or(0);
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: both pointers are to live values of the types localtime_r expects.
    unsafe { libc::localtime_r(&secs, &mut tm) };
    ((secs + tm.tm_gmtoff).div_euclid(86_400), tm.tm_year + 1900, tm.tm_mon as u32, tm.tm_mday as u32)
}

/// Days since the epoch in this machine's time zone, and the date's (year, month, day).
#[cfg(windows)]
fn local_day(at: SystemTime) -> (i64, i32, u32, u32) {
    use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows_sys::Win32::System::Time::{
        FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime,
    };

    // Windows FILETIME epoch is 1601-01-01; Unix epoch is 11644473600 seconds later.
    const WINDOWS_TO_UNIX_SECS: u64 = 11_644_473_600;
    let secs = at.duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let ticks = (secs + WINDOWS_TO_UNIX_SECS) * 10_000_000;
    let ft = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    let mut utc_st = SYSTEMTIME { wYear: 0, wMonth: 0, wDayOfWeek: 0, wDay: 0, wHour: 0, wMinute: 0, wSecond: 0, wMilliseconds: 0 };
    let mut local_st = utc_st;
    let mut local_ft = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    unsafe {
        FileTimeToSystemTime(&ft, &mut utc_st);
        SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc_st, &mut local_st);
        SystemTimeToFileTime(&local_st, &mut local_ft);
    }
    let local_ticks = ((local_ft.dwHighDateTime as u64) << 32) | (local_ft.dwLowDateTime as u64);
    let local_unix_secs = (local_ticks / 10_000_000) as i64 - WINDOWS_TO_UNIX_SECS as i64;
    (local_unix_secs.div_euclid(86_400), local_st.wYear as i32, (local_st.wMonth as u32).saturating_sub(1), local_st.wDay as u32)
}

/// The heading a project is listed under: Today, Yesterday, or its date. `at` is in
/// milliseconds since 1970, as the store records it.
pub fn day_label(at: i64, now: SystemTime) -> String {
    let at = SystemTime::UNIX_EPOCH + Duration::from_millis(at.max(0) as u64);
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let ((day, year, month, date), (today, this_year, ..)) = (local_day(at), local_day(now));
    match today - day {
        d if d <= 0 => "Today".into(),
        1 => "Yesterday".into(),
        _ if year == this_year => format!("{} {date}", MONTHS[month as usize % 12]),
        _ => format!("{} {date}, {year}", MONTHS[month as usize % 12]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_made_safe_for_a_folder() {
        assert_eq!(safe_title("  A USB-C / LiPo charger:\n3.3 V rail  "), "A USB-C LiPo charger 3.3 V rail");
        assert_eq!(safe_title(&"word ".repeat(40)), "word word word word word word word word word");
        assert_eq!(safe_title("..."), "");
    }

    #[test]
    fn days_are_named_from_today_back() {
        let now = SystemTime::now();
        let ms = |t: SystemTime| t.duration_since(SystemTime::UNIX_EPOCH).unwrap().as_millis() as i64;
        assert_eq!(day_label(ms(now), now), "Today");
        assert_eq!(day_label(ms(now + Duration::from_secs(3600)), now), "Today");
        let long_ago = day_label(ms(now - Duration::from_secs(86_400 * 400)), now);
        assert!(long_ago.contains(", "), "{long_ago}");
    }
}
