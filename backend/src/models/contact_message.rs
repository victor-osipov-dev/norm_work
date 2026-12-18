use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "contact_messages")]
pub struct ContactMessage {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub user_id: i64,
    pub target_type: String,
    pub target_id: i64,
    pub message: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
