//! Internal HTTP Date formatting, reused from bug-fix without its parsing API.

use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct HttpDate(u64);

impl HttpDate {
    pub(crate) const fn from_unix_secs(secs: u64) -> Self {
        Self(secs)
    }

    /// Current wall-clock time; None when it predates the Unix epoch.
    pub(crate) fn now() -> Option<Self> {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .map(|duration| Self::from_unix_secs(duration.as_secs()))
    }

    /// Format as IMF-fixdate.
    pub fn to_imf_fixdate(self) -> String {
        let secs = self.0;
        let days = (secs / 86_400) as i64;
        let tod = (secs % 86_400) as u32;
        let (year, month, day) = civil_from_days(days);
        let dow = weekday_from_days(days);
        format!(
            "{}, {:02} {} {:04} {:02}:{:02}:{:02} GMT",
            WEEKDAYS[dow as usize],
            day,
            MONTHS[(month - 1) as usize],
            year,
            tod / 3600,
            (tod / 60) % 60,
            tod % 60,
        )
    }
}

impl fmt::Display for HttpDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_imf_fixdate())
    }
}

const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn civil_from_days(z: i64) -> (u32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as u32, m, d)
}

// 1970-01-01 was a Thursday. 0=Sun, 4=Thu.
fn weekday_from_days(z: i64) -> u32 {
    (((z + 4) % 7 + 7) % 7) as u32
}

#[cfg(test)]
mod tests {
    use super::HttpDate;

    #[test]
    fn formats_rfc_example() {
        assert_eq!(
            HttpDate::from_unix_secs(784_111_777).to_imf_fixdate(),
            "Sun, 06 Nov 1994 08:49:37 GMT"
        );
    }

    #[test]
    fn formats_epoch_and_time_beyond_signed_32_bit_seconds() {
        assert_eq!(
            HttpDate::from_unix_secs(0).to_imf_fixdate(),
            "Thu, 01 Jan 1970 00:00:00 GMT"
        );
        assert_eq!(
            HttpDate::from_unix_secs(2_147_483_648).to_imf_fixdate(),
            "Tue, 19 Jan 2038 03:14:08 GMT"
        );
    }
}
