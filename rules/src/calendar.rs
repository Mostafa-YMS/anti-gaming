//! Days that start at 7:00 AM and weeks that start on Saturday.

use jiff::{
    Timestamp, ToSpan,
    civil::{Date, Time, Weekday, time},
    tz::TimeZone,
};

const DAY_STARTS_AT: Time = time(7, 0, 0, 0);

/// The day a moment belongs to. 3:00 AM on Tuesday still belongs to Monday.
pub(crate) fn day_of(moment: Timestamp, zone: &TimeZone) -> Date {
    let local = zone.to_datetime(moment);
    if local.time() < DAY_STARTS_AT {
        days_after(local.date(), -1)
    } else {
        local.date()
    }
}

/// The moment a day begins.
pub(crate) fn start_of(day: Date, zone: &TimeZone) -> Timestamp {
    // This only fails at the very end of the calendar, in the year 9999.
    zone.to_timestamp(day.to_datetime(DAY_STARTS_AT))
        .unwrap_or(Timestamp::MAX)
}

/// The Saturday that begins a day's week.
pub(crate) fn week_of(day: Date) -> Date {
    days_after(day, -i64::from(day.weekday().since(Weekday::Saturday)))
}

/// The date of a weekday in the week that begins on `week`.
pub(crate) fn date_in_week(week: Date, weekday: Weekday) -> Date {
    days_after(week, i64::from(weekday.since(Weekday::Saturday)))
}

pub(crate) fn days_after(day: Date, days: i64) -> Date {
    day.saturating_add(days.days())
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn a_day_runs_from_seven_to_seven() {
        let zone = TimeZone::fixed(jiff::tz::offset(2));
        let moment = |hour, minute| {
            zone.to_timestamp(date(2026, 12, 29).at(hour, minute, 0, 0))
                .unwrap()
        };

        assert_eq!(day_of(moment(6, 59), &zone), date(2026, 12, 28));
        assert_eq!(day_of(moment(7, 0), &zone), date(2026, 12, 29));
        assert_eq!(start_of(date(2026, 12, 29), &zone), moment(7, 0));
    }

    #[test]
    fn a_week_runs_from_saturday_to_friday() {
        let saturday = date(2026, 12, 26);

        for days in 0..7 {
            assert_eq!(week_of(days_after(saturday, days)), saturday);
        }
        assert_eq!(week_of(days_after(saturday, 7)), date(2027, 1, 2));
        assert_eq!(date_in_week(saturday, Weekday::Friday), date(2027, 1, 1));
    }
}
