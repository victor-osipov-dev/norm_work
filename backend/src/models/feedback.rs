use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "feedbacks")]
pub struct Feedback {
    pub id: i64,
    pub text: String,
    pub estimation: i64,
    pub post_id: i64,
    pub user_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
