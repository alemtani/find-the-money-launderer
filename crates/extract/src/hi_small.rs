//! HI-Small's file formats: its names for currencies, payment formats and typologies, its
//! timestamps and its bank IDs.

use scenario::{Currency, PaymentFormat, Typology, Weekday};

/// The currency for a name in HI-Small's `Receiving Currency` and `Payment Currency` columns.
pub fn currency(name: &str) -> Option<Currency> {
    Some(match name {
        "Australian Dollar" => Currency::AUD,
        "Brazil Real" => Currency::BRL,
        "Bitcoin" => Currency::BTC,
        "Canadian Dollar" => Currency::CAD,
        "Swiss Franc" => Currency::CHF,
        "Yuan" => Currency::CNY,
        "Euro" => Currency::EUR,
        "UK Pound" => Currency::GBP,
        "Shekel" => Currency::ILS,
        "Rupee" => Currency::INR,
        "Yen" => Currency::JPY,
        "Mexican Peso" => Currency::MXN,
        "Ruble" => Currency::RUB,
        "Saudi Riyal" => Currency::SAR,
        "US Dollar" => Currency::USD,
        _ => return None,
    })
}

/// The payment format for a name in HI-Small's `Payment Format` column.
pub fn payment_format(name: &str) -> Option<PaymentFormat> {
    Some(match name {
        "ACH" => PaymentFormat::Ach,
        "Bitcoin" => PaymentFormat::Bitcoin,
        "Cash" => PaymentFormat::Cash,
        "Cheque" => PaymentFormat::Cheque,
        "Credit Card" => PaymentFormat::CreditCard,
        "Reinvestment" => PaymentFormat::Reinvestment,
        "Wire" => PaymentFormat::Wire,
        _ => return None,
    })
}

/// The typology for a name in a `BEGIN LAUNDERING ATTEMPT - <NAME>` line of the patterns file.
pub fn typology(name: &str) -> Option<Typology> {
    Some(match name {
        "FAN-IN" => Typology::FanIn,
        "FAN-OUT" => Typology::FanOut,
        "GATHER-SCATTER" => Typology::GatherScatter,
        "SCATTER-GATHER" => Typology::ScatterGather,
        "CYCLE" => Typology::Cycle,
        "BIPARTITE" => Typology::Bipartite,
        "STACK" => Typology::Stack,
        "RANDOM" => Typology::Random,
        _ => return None,
    })
}

/// A bank ID without leading zeros: the transactions file writes `010` for the accounts
/// file's `10` (spike/FINDINGS.md §1).
pub(crate) fn normalize_bank(id: &str) -> String {
    let trimmed = id.trim_start_matches('0');
    if trimmed.is_empty() { "0" } else { trimmed }.to_string()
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
        let b = text.as_bytes();
        let shape = b.len() == 16 && b[4] == b'/' && b[7] == b'/' && b[10] == b' ' && b[13] == b':';
        if !shape {
            return None;
        }
        let num = |from: usize, to: usize| -> Option<u16> {
            let digits = text.get(from..to)?;
            digits
                .bytes()
                .all(|c| c.is_ascii_digit())
                .then(|| digits.parse().ok())?
        };
        let t = Self {
            year: num(0, 4)?,
            month: u8::try_from(num(5, 7)?).ok()?,
            day: u8::try_from(num(8, 10)?).ok()?,
            hour: u8::try_from(num(11, 13)?).ok()?,
            minute: u8::try_from(num(14, 16)?).ok()?,
        };
        let date_ok =
            (1..=12).contains(&t.month) && (1..=days_in_month(t.year, t.month)).contains(&t.day);
        (date_ok && t.hour < 24 && t.minute < 60).then_some(t)
    }

    /// Days since 1970-01-01 of the timestamp's date (Howard Hinnant's `days_from_civil`).
    pub(crate) fn days_since_epoch(&self) -> i64 {
        let (m, d) = (i64::from(self.month), i64::from(self.day));
        let y = i64::from(self.year) - i64::from(m <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The weekday of the timestamp's date.
    pub(crate) fn weekday(&self) -> Weekday {
        // 1970-01-01 was a Thursday.
        const FROM_THURSDAY: [Weekday; 7] = [
            Weekday::Thursday,
            Weekday::Friday,
            Weekday::Saturday,
            Weekday::Sunday,
            Weekday::Monday,
            Weekday::Tuesday,
            Weekday::Wednesday,
        ];
        let i = usize::try_from(self.days_since_epoch().rem_euclid(7)).expect("0..7");
        FROM_THURSDAY[i]
    }

    /// Minutes since midnight.
    pub(crate) fn minute_of_day(&self) -> u16 {
        u16::from(self.hour) * 60 + u16::from(self.minute)
    }
}

fn days_in_month(year: u16, month: u8) -> u8 {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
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
