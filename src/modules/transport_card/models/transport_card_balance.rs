use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

/// What a transport card had when Tacom was last asked on a day.
#[model]
pub struct TransportCardBalance {
    pub id: u64,
    pub transport_card_id: u64,
    pub day: Date,
    pub balance: Decimal,
    pub card_number: String,
    pub last_used_at: Option<String>,
    pub holder_name: Option<String>,
    pub fetched_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
