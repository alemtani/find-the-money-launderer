//! HI-Small's file formats: its names for currencies, payment formats and typologies, its
//! timestamps and its bank IDs.

use scenario::{Currency, PaymentFormat, Typology, Weekday};

/// The currency for a name in HI-Small's `Receiving Currency` and `Payment Currency` columns.
pub fn currency(name: &str) -> Option<Currency> {
    todo!("{name}")
}

/// The payment format for a name in HI-Small's `Payment Format` column.
pub fn payment_format(name: &str) -> Option<PaymentFormat> {
    todo!("{name}")
}

/// The typology for a name in a `BEGIN LAUNDERING ATTEMPT - <NAME>` line of the patterns file.
pub fn typology(name: &str) -> Option<Typology> {
    todo!("{name}")
}

/// A bank ID without leading zeros: the transactions file writes `010` for the accounts
/// file's `10` (spike/FINDINGS.md §1).
pub(crate) fn normalize_bank(id: &str) -> String {
    todo!("{id}")
}

/// A timestamp to the minute, `YYYY/MM/DD HH:MM`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Timestamp {
    pub(crate) year: u16,
    pub(crate) month: u8,
    pub(crate) day: u8,
    pub(crate) hour: u8,
    pub(crate) minute: u8,
}

impl Timestamp {
    /// Parses `YYYY/MM/DD HH:MM`, refusing dates and times that don't exist.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        todo!("{text}")
    }

    /// Days since 1970-01-01 of the timestamp's date.
    pub(crate) fn days_since_epoch(&self) -> i64 {
        todo!()
    }

    /// The weekday of the timestamp's date.
    pub(crate) fn weekday(&self) -> Weekday {
        todo!()
    }

    /// Minutes since midnight.
    pub(crate) fn minute_of_day(&self) -> u16 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts(text: &str) -> Timestamp {
        Timestamp::parse(text).unwrap()
    }

    #[test]
    fn parses_hi_smalls_timestamp() {
        assert_eq!(
            ts("2022/09/01 05:14"),
            Timestamp {
                year: 2022,
                month: 9,
                day: 1,
                hour: 5,
                minute: 14,
            }
        );
    }

    #[test]
    fn refuses_dates_and_times_that_do_not_exist() {
        for bad in [
            "2022/13/01 00:00",
            "2022/00/01 00:00",
            "2022/04/31 00:00",
            "2022/01/00 00:00",
            "2022/01/32 00:00",
            "2022/02/29 00:00",
            "1900/02/29 00:00",
            "2022/01/01 24:00",
            "2022/01/01 00:60",
            "2022-01-01 00:00",
            "2022/01/01T00:00",
            "2022/01/01 00:00:00",
            "2022/1/01 00:00",
            "22/01/01 00:00",
            "2022/01/01 0:00",
            "",
        ] {
            assert_eq!(Timestamp::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn accepts_leap_days_and_the_last_minute() {
        for good in [
            "2024/02/29 00:00",
            "2000/02/29 00:00",
            "2022/12/31 23:59",
            "2022/01/31 00:00",
        ] {
            assert!(Timestamp::parse(good).is_some(), "{good}");
        }
    }

    #[test]
    fn days_since_epoch_matches_known_dates() {
        // 1970-01-01 is day 0; 2000-03-01 is 30 years (7 leap days) plus Jan and Feb 2000:
        // 30 * 365 + 7 + 31 + 29 = 11017. 2022-09-01 is 19236.
        assert_eq!(ts("1970/01/01 00:00").days_since_epoch(), 0);
        assert_eq!(ts("1969/12/31 23:59").days_since_epoch(), -1);
        assert_eq!(ts("2000/03/01 00:00").days_since_epoch(), 11017);
        assert_eq!(ts("2022/09/01 12:00").days_since_epoch(), 19236);
        assert_eq!(
            ts("2022/03/01 00:00").days_since_epoch() - ts("2022/02/27 00:00").days_since_epoch(),
            2
        );
        assert_eq!(
            ts("2024/03/01 00:00").days_since_epoch() - ts("2024/02/28 00:00").days_since_epoch(),
            2
        );
    }

    #[test]
    fn weekdays_match_known_dates() {
        // 1970-01-01 was a Thursday, and so was 2022-09-01, HI-Small's first day.
        let week = [
            ("2022/09/01 00:00", Weekday::Thursday),
            ("2022/09/02 00:00", Weekday::Friday),
            ("2022/09/03 00:00", Weekday::Saturday),
            ("2022/09/04 00:00", Weekday::Sunday),
            ("2022/09/05 00:00", Weekday::Monday),
            ("2022/09/06 00:00", Weekday::Tuesday),
            ("2022/09/07 00:00", Weekday::Wednesday),
            ("1969/12/31 00:00", Weekday::Wednesday),
        ];
        for (date, day) in week {
            assert_eq!(ts(date).weekday(), day, "{date}");
        }
    }

    #[test]
    fn minute_of_day_counts_from_midnight() {
        assert_eq!(ts("2022/09/01 00:00").minute_of_day(), 0);
        assert_eq!(ts("2022/09/01 14:30").minute_of_day(), 870);
        assert_eq!(ts("2022/09/01 23:59").minute_of_day(), 1439);
    }

    #[test]
    fn bank_ids_lose_their_leading_zeros() {
        assert_eq!(normalize_bank("010"), "10");
        assert_eq!(normalize_bank("10"), "10");
        assert_eq!(normalize_bank("1001"), "1001");
        assert_eq!(normalize_bank("000"), "0");
    }
}
