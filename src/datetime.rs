use chrono::{DateTime, Datelike, Days, Local, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Weekday};

/// Parse a flexible user-entered date/time string into a canonical ISO 8601 string:
/// - Date + time -> `YYYY-MM-DDTHH:MM:SS`
/// - Date only   -> `YYYY-MM-DD`
/// - Time only   -> `<today>THH:MM:SS`
pub fn parse_to_iso(input: &str) -> Result<String, String> {
    let today = Local::now().date_naive();
    parse_to_iso_with_today(input, today)
}

pub fn parse_to_iso_with_today(input: &str, today: NaiveDate) -> Result<String, String> {
    let raw = input.trim();
    if raw.is_empty() {
        return Err("Date/time cannot be empty".into());
    }

    // 1. RFC 3339 / ISO 8601 with timezone offset (e.g. 2026-04-15T14:30:00Z)
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        let local_dt = dt.with_timezone(&Local).naive_local();
        return Ok(format_iso_datetime(local_dt));
    }

    // 2. ISO 8601 naive datetime
    for fmt in [
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
    ] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(raw, fmt) {
            return Ok(format_iso_datetime(dt));
        }
    }

    // 3. ISO 8601 date-only
    if let Ok(d) = NaiveDate::parse_from_str(raw, "%Y-%m-%d") {
        return Ok(format_iso_date(d));
    }

    // 4. Time-only (e.g. "11:30 AM", "2pm", "14:30")
    if let Some(t) = parse_time_str(raw) {
        return Ok(format_iso_datetime(today.and_time(t)));
    }

    // 5. Date-only in flexible formats (e.g. "Thu", "tomorrow", "Apr 15", "04/15/2026")
    if let Some(d) = parse_date_str(raw, today) {
        return Ok(format_iso_date(d));
    }

    // 6. Combined "<date> [at] <time>" (split from the right to extract trailing time)
    if let Some((date_part, time_part)) = split_date_and_time(raw) {
        if let (Some(d), Some(t)) = (parse_date_str(date_part, today), parse_time_str(time_part)) {
            return Ok(format_iso_datetime(d.and_time(t)));
        }
    }

    Err("Unrecognized date/time. Try e.g. 11:30 AM, 14:30, Thu, Apr 15, or 2026-04-15 14:30".into())
}

/// Format an ISO 8601 string (`YYYY-MM-DDTHH:MM:SS` or `YYYY-MM-DD`) into a
/// clean, minimal label for display in task rows.
pub fn format_display(iso: &str) -> String {
    let today = Local::now().date_naive();
    format_display_with_today(iso, today)
}

pub fn format_display_with_today(iso: &str, today: NaiveDate) -> String {
    if let Ok(dt) = NaiveDateTime::parse_from_str(iso, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(iso, "%Y-%m-%dT%H:%M"))
    {
        let time_str = format_12h(dt.time());
        let date = dt.date();
        if date == today {
            return time_str;
        }
        return format!("{} · {}", format_short_date(date, today), time_str);
    }

    if let Ok(d) = NaiveDate::parse_from_str(iso, "%Y-%m-%d") {
        return format_short_date(d, today);
    }

    iso.to_string()
}

fn format_iso_datetime(dt: NaiveDateTime) -> String {
    dt.format("%Y-%m-%dT%H:%M:%S").to_string()
}

fn format_iso_date(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

fn format_12h(t: NaiveTime) -> String {
    let (is_pm, hour12) = t.hour12();
    let suffix = if is_pm { "PM" } else { "AM" };
    format!("{}:{:02} {}", hour12, t.minute(), suffix)
}

fn format_short_date(date: NaiveDate, today: NaiveDate) -> String {
    let diff = date.signed_duration_since(today).num_days();
    if diff == 0 {
        "Today".into()
    } else if diff == 1 {
        "Tomorrow".into()
    } else if diff == -1 {
        "Yesterday".into()
    } else if (2..=6).contains(&diff) {
        date.format("%a").to_string()
    } else if date.year() == today.year() {
        date.format("%b %-d").to_string()
    } else {
        date.format("%b %-d, %Y").to_string()
    }
}

fn split_date_and_time(raw: &str) -> Option<(&str, &str)> {
    // Try splitting by the last 2 tokens first (e.g. "2:30 PM"), then last 1 token (e.g. "14:30", "2pm")
    let trimmed = raw.trim();
    let bytes = trimmed.as_bytes();

    // Collect whitespace-separated token byte ranges
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        spans.push((start, i));
    }

    if spans.len() < 2 {
        return None;
    }

    // Try last 2 tokens as time (e.g. "11:30 AM" or "2 pm")
    if spans.len() >= 3 {
        let time_start = spans[spans.len() - 2].0;
        let time_part = &trimmed[time_start..];
        if parse_time_str(time_part).is_some() {
            let date_part = strip_trailing_connector(&trimmed[..time_start]);
            if !date_part.is_empty() {
                return Some((date_part, time_part));
            }
        }
    }

    // Try last 1 token as time (e.g. "14:30", "2:30pm", "9am")
    let time_start = spans[spans.len() - 1].0;
    let time_part = &trimmed[time_start..];
    if parse_time_str(time_part).is_some() {
        let date_part = strip_trailing_connector(&trimmed[..time_start]);
        if !date_part.is_empty() {
            return Some((date_part, time_part));
        }
    }

    None
}

fn strip_trailing_connector(s: &str) -> &str {
    let s = s.trim_end().trim_end_matches(',').trim_end();
    if let Some(prefix) = s.strip_suffix(" at").or_else(|| s.strip_suffix(" AT")) {
        prefix.trim_end().trim_end_matches(',').trim_end()
    } else if let Some(prefix) = s.strip_suffix(" @") {
        prefix.trim_end().trim_end_matches(',').trim_end()
    } else {
        s
    }
}

fn parse_time_str(input: &str) -> Option<NaiveTime> {
    let s = input.trim();
    if s.is_empty() {
        return None;
    }

    // 24-hour formats: "14:30", "9:05", "14:30:00"
    for fmt in ["%H:%M:%S", "%H:%M"] {
        if let Ok(t) = NaiveTime::parse_from_str(s, fmt) {
            return Some(t);
        }
    }

    // 12-hour formats: "2:30 PM", "2:30pm", "2 PM", "2pm", "11:30:00 AM"
    let lower = s.to_ascii_lowercase();
    let (num_part, is_pm) = if let Some(p) = lower.strip_suffix("am") {
        (p.trim(), false)
    } else if let Some(p) = lower.strip_suffix("pm") {
        (p.trim(), true)
    } else {
        return None;
    };

    let (hour, minute, second): (u32, u32, u32) = if num_part.contains(':') {
        let parts: Vec<&str> = num_part.split(':').collect();
        if parts.len() == 2 {
            (parts[0].parse().ok()?, parts[1].parse().ok()?, 0)
        } else if parts.len() == 3 {
            (
                parts[0].parse().ok()?,
                parts[1].parse().ok()?,
                parts[2].parse().ok()?,
            )
        } else {
            return None;
        }
    } else {
        (num_part.parse().ok()?, 0, 0)
    };

    if hour == 0 || hour > 12 || minute >= 60 || second >= 60 {
        return None;
    }

    let hour24 = match (hour, is_pm) {
        (12, false) => 0,
        (12, true) => 12,
        (h, false) => h,
        (h, true) => h + 12,
    };

    NaiveTime::from_hms_opt(hour24, minute, second)
}

fn parse_date_str(input: &str, today: NaiveDate) -> Option<NaiveDate> {
    let s = input.trim().trim_end_matches(',');
    if s.is_empty() {
        return None;
    }

    let lower = s.to_ascii_lowercase();

    // Relative keywords
    match lower.as_str() {
        "today" | "tod" => return Some(today),
        "tomorrow" | "tom" | "tmr" => return today.checked_add_days(Days::new(1)),
        "yesterday" | "yest" => return today.checked_sub_days(Days::new(1)),
        _ => {}
    }

    // "next <weekday>"
    if let Some(rest) = lower.strip_prefix("next ") {
        if let Some(wd) = parse_weekday(rest.trim()) {
            let today_num = today.weekday().num_days_from_monday() as i64;
            let target_num = wd.num_days_from_monday() as i64;
            let mut delta = (target_num - today_num).rem_euclid(7);
            if delta == 0 {
                delta = 7;
            }
            return today.checked_add_days(Days::new(delta as u64));
        }
    }

    // Weekday alone (e.g. "Thu", "Thursday")
    if let Some(wd) = parse_weekday(&lower) {
        let today_num = today.weekday().num_days_from_monday() as i64;
        let target_num = wd.num_days_from_monday() as i64;
        let delta = (target_num - today_num).rem_euclid(7);
        return today.checked_add_days(Days::new(delta as u64));
    }

    // Full date formats with explicit year
    for fmt in [
        "%Y-%m-%d",
        "%Y/%m/%d",
        "%Y.%m.%d",
        "%m/%d/%Y",
        "%m-%d-%Y",
        "%b %d, %Y",
        "%b %d %Y",
        "%B %d, %Y",
        "%B %d %Y",
        "%d %b %Y",
        "%d %B %Y",
    ] {
        if let Ok(d) = NaiveDate::parse_from_str(s, fmt) {
            return Some(d);
        }
    }

    // Short numeric slash/dash date without year: "4/15", "04/15", "4-15"
    if let Some((m_str, d_str)) = s.split_once('/').or_else(|| s.split_once('-')) {
        if !d_str.contains('/') && !d_str.contains('-') {
            if let (Ok(month), Ok(day)) = (m_str.trim().parse::<u32>(), d_str.trim().parse::<u32>())
            {
                if let Some(d) = NaiveDate::from_ymd_opt(today.year(), month, day) {
                    return Some(d);
                }
            }
        }
    }

    // Month name + day without year: "Apr 15", "April 15", "15 Apr"
    let with_year = format!("{s} {}", today.year());
    for fmt in ["%b %d %Y", "%B %d %Y", "%d %b %Y", "%d %B %Y"] {
        if let Ok(d) = NaiveDate::parse_from_str(&with_year, fmt) {
            return Some(d);
        }
    }

    None
}

fn parse_weekday(s: &str) -> Option<Weekday> {
    match s {
        "mon" | "monday" => Some(Weekday::Mon),
        "tue" | "tues" | "tuesday" => Some(Weekday::Tue),
        "wed" | "wednesday" => Some(Weekday::Wed),
        "thu" | "thur" | "thurs" | "thursday" => Some(Weekday::Thu),
        "fri" | "friday" => Some(Weekday::Fri),
        "sat" | "saturday" => Some(Weekday::Sat),
        "sun" | "sunday" => Some(Weekday::Sun),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ref_today() -> NaiveDate {
        // Monday, Nov 30, 2026
        NaiveDate::from_ymd_opt(2026, 11, 30).unwrap()
    }

    #[test]
    fn parses_time_only_to_iso_datetime() {
        let today = ref_today();
        assert_eq!(
            parse_to_iso_with_today("11:30 AM", today).unwrap(),
            "2026-11-30T11:30:00"
        );
        assert_eq!(
            parse_to_iso_with_today("2pm", today).unwrap(),
            "2026-11-30T14:00:00"
        );
        assert_eq!(
            parse_to_iso_with_today("14:15", today).unwrap(),
            "2026-11-30T14:15:00"
        );
    }

    #[test]
    fn parses_various_date_formats_to_iso() {
        let today = ref_today();
        assert_eq!(
            parse_to_iso_with_today("2026-12-05", today).unwrap(),
            "2026-12-05"
        );
        assert_eq!(
            parse_to_iso_with_today("12/5/2026", today).unwrap(),
            "2026-12-05"
        );
        assert_eq!(
            parse_to_iso_with_today("Dec 5", today).unwrap(),
            "2026-12-05"
        );
        assert_eq!(
            parse_to_iso_with_today("Thu", today).unwrap(),
            "2026-12-03"
        );
        assert_eq!(
            parse_to_iso_with_today("tomorrow", today).unwrap(),
            "2026-12-01"
        );
    }

    #[test]
    fn parses_combined_date_and_time_to_iso() {
        let today = ref_today();
        assert_eq!(
            parse_to_iso_with_today("2026-12-03 14:30", today).unwrap(),
            "2026-12-03T14:30:00"
        );
        assert_eq!(
            parse_to_iso_with_today("Thu 2:30 PM", today).unwrap(),
            "2026-12-03T14:30:00"
        );
        assert_eq!(
            parse_to_iso_with_today("Dec 5, 2026 at 9am", today).unwrap(),
            "2026-12-05T09:00:00"
        );
        assert_eq!(
            parse_to_iso_with_today("12/5 4:15pm", today).unwrap(),
            "2026-12-05T16:15:00"
        );
    }

    #[test]
    fn formats_iso_for_minimal_display() {
        let today = ref_today();
        assert_eq!(
            format_display_with_today("2026-11-30T11:30:00", today),
            "11:30 AM"
        );
        assert_eq!(
            format_display_with_today("2026-12-01T14:00:00", today),
            "Tomorrow · 2:00 PM"
        );
        assert_eq!(
            format_display_with_today("2026-12-03", today),
            "Thu"
        );
        assert_eq!(
            format_display_with_today("2026-12-15T09:00:00", today),
            "Dec 15 · 9:00 AM"
        );
    }
}
