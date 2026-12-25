//! The month the screens work on, held as the date of its first day.

use laravel::time::ToSpan;
use laravel::time::civil::{Date, date};
use laravel::validation::{Field, RuleError, ValidationRule};

/// The first month the screens navigate to. Earlier months are still served.
pub const MINIMUM: Date = date(2025, 9, 1);

/// Reads `YYYY-MM`, `YYYY-MM-DD` or `DD-MM-YYYY`.
pub fn parse(text: &str) -> Option<Date> {
    let parts: Vec<&str> = text.split('-').collect();
    let (year, month, day) = match parts[..] {
        [year, month] => (year, month, "01"),
        [year, month, day] if year.len() == 4 => (year, month, day),
        [day, month, year] => (year, month, day),
        _ => return None,
    };

    let digits = |part: &str, width| part.len() == width && part.bytes().all(|byte| byte.is_ascii_digit());
    if !(digits(year, 4) && digits(month, 2) && digits(day, 2)) {
        return None;
    }

    let parsed = Date::new(year.parse().ok()?, month.parse().ok()?, day.parse().ok()?).ok()?;

    Some(parsed.first_of_month())
}

/// Accepts what [`parse`] reads.
pub struct ValidPeriod;

impl ValidationRule for ValidPeriod {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()).and_then(parse) {
            Some(_) => Ok(()),
            None => Err(field.reject("The :attribute field must be a valid month.")),
        }
    }
}

pub fn format(period: Date) -> String {
    period.strftime("%Y-%m").to_string()
}

/// Today in Brasília, where the household's days begin and end.
pub fn today() -> laravel::Result<Date> {
    Ok(laravel::now().in_tz("America/Sao_Paulo")?.date())
}

/// The month to open when none is asked for: the one that just closed, from [`MINIMUM`] on.
pub fn default() -> laravel::Result<Date> {
    let previous = today()?.first_of_month().checked_sub(1.month())?;

    Ok(previous.max(MINIMUM))
}
