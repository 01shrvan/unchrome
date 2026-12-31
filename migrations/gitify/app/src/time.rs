use std::time::{SystemTime, UNIX_EPOCH};

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
pub const DAY: i64 = 24 * HOUR;
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

pub fn relative(then: i64, now: i64) -> String {
    let elapsed = (now - then).max(0);

    if elapsed < MINUTE {
        "now".to_string()
    } else if elapsed < HOUR {
        count(elapsed / MINUTE, "minute")
    } else if elapsed < DAY {
        count(elapsed / HOUR, "hour")
    } else if elapsed < 30 * DAY {
        match elapsed / DAY {
            1 => "yesterday".to_string(),
            days => count(days, "day"),
        }
    } else {
        format!("on {}", date(then))
    }
}

fn count(amount: i64, unit: &str) -> String {
    let plural = if amount == 1 { "" } else { "s" };
    format!("{amount} {unit}{plural} ago")
}

pub fn date(seconds: i64) -> String {
    let (year, month, day) = civil_date(seconds.div_euclid(DAY));
    format!("{} {day}, {year}", MONTHS[month - 1])
}

fn civil_date(days: i64) -> (i64, usize, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month as usize, day)
}
