use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct File {
    pub id: i64,
    pub fileable_type: String,
    pub fileable_id: i64,
    pub url: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
