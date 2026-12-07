use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ScannedBlock {
    pub id: u64,
    pub height: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
