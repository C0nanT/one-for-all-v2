//! Money is an exact decimal, stored as `decimal(15,2)` and sent to the screens as text.

use laravel::validation::{Field, Rule, RuleError, ValidationRule};

/// An amount the screens' 14-digit money field can hold: from zero up, with at most two places.
pub struct Money;

impl ValidationRule for Money {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        for rule in [
            Rule::decimal_between(0, 2),
            Rule::min_value(0),
            Rule::max_value(999_999_999_999.99),
        ] {
            rule.validate(field).await?;
        }

        Ok(())
    }
}
