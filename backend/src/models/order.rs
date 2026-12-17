use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Order {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub category: String,
    pub min_price: i64,
    pub max_price: i64,
    pub user_id: i64,
    #[default]
    pub number_feedbacks: i64,
    #[default]
    pub is_viewed: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
