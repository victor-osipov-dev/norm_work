use laravel::auth::Auth;
use laravel::db;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use crate::http::handlers::posts::CATEGORIES;
use crate::models::{User, UserPublic};

#[laravel::query]
pub struct OrdersParams {
    pub query: Option<String>,
    pub min_price: Option<i64>,
    pub max_price: Option<i64>,
    pub category: Option<String>,
    #[default = 1]
    pub page: i64,
    #[default = 10]
    pub per_page: i64,
}

#[derive(Debug, Serialize)]
pub struct OrderDto {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub category: String,
    pub min_price: i64,
    pub max_price: i64,
    pub user: UserPublic,
    pub number_feedbacks: i64,
    pub is_viewed: bool,
    pub is_favorite: bool,
}

#[derive(db::FromRow)]
struct OrderRow {
    id: i64,
    title: String,
    description: String,
    category: String,
    min_price: i64,
    max_price: i64,
    number_feedbacks: i64,
    is_viewed: i64,
    is_favorite: i64,
    user_id: i64,
    user_first_name: String,
    user_last_name: Option<String>,
    user_avatar: Option<String>,
    user_balance: i64,
    user_rating: Option<f64>,
    user_feedbacks_number: i64,
}

pub async fn index(
    Query(filters): Query<OrdersParams>,
    auth: Auth<User>,
) -> laravel::Result<Json<Value>> {
    let viewer_id = auth.user().await?.map(|user| user.id).unwrap_or(0);
    let query = filters.query.unwrap_or_default().trim().to_string();
    if query.chars().count() > 200 {
        laravel::abort!(422, "Поисковый запрос слишком длинный");
    }

    let category = filters
        .category
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    if let Some(ref value) = category {
        if !CATEGORIES.contains(&value.as_str()) {
            laravel::abort!(422, "Недопустимая категория");
        }
    }

    let page = filters.page.max(1);
    let per_page = filters.per_page.clamp(1, 100);
    let offset = (page - 1) * per_page;
    let like = format!("%{}%", query.to_lowercase());
    let min_price = filters.min_price;
    let max_price = filters.max_price;

    let total = db::query!(
        r#"
        SELECT COUNT(*)
        FROM orders o
        WHERE ({query} = '' OR LOWER(o.title) LIKE {like} OR LOWER(o.description) LIKE {like})
          AND ({category} IS NULL OR o.category = {category})
          AND ({min_price} IS NULL OR o.max_price >= {min_price})
          AND ({max_price} IS NULL OR o.min_price <= {max_price})
        "#
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let rows = db::query!(
        r#"
        SELECT
            o.id,
            o.title,
            o.description,
            o.category,
            o.min_price,
            o.max_price,
            o.number_feedbacks,
            o.is_viewed,
            EXISTS(
                SELECT 1 FROM order_favorites fav
                 WHERE fav.order_id = o.id AND fav.user_id = {viewer_id}
            ) AS is_favorite,
            u.id AS user_id,
            u.first_name AS user_first_name,
            u.last_name AS user_last_name,
            u.avatar AS user_avatar,
            u.balance AS user_balance,
            (SELECT ROUND(AVG(f.estimation), 2)
               FROM feedbacks f JOIN posts p2 ON p2.id = f.post_id
              WHERE p2.user_id = u.id) AS user_rating,
            (SELECT COALESCE(SUM(c), 0)
               FROM (
                   SELECT COUNT(DISTINCT f.user_id) AS c
                     FROM feedbacks f JOIN posts p3 ON p3.id = f.post_id
                    WHERE p3.user_id = u.id
                    GROUP BY p3.id
               )) AS user_feedbacks_number
        FROM orders o
        JOIN users u ON u.id = o.user_id
        WHERE ({query} = '' OR LOWER(o.title) LIKE {like} OR LOWER(o.description) LIKE {like})
          AND ({category} IS NULL OR o.category = {category})
          AND ({min_price} IS NULL OR o.max_price >= {min_price})
          AND ({max_price} IS NULL OR o.min_price <= {max_price})
        ORDER BY o.id
        LIMIT {per_page} OFFSET {offset}
        "#
    )
    .select_as::<OrderRow>()
    .await?;

    let items: Vec<OrderDto> = rows
        .into_iter()
        .map(|row| OrderDto {
            id: row.id,
            title: row.title,
            description: row.description,
            category: row.category,
            min_price: row.min_price,
            max_price: row.max_price,
            user: UserPublic {
                id: row.user_id,
                first_name: row.user_first_name,
                last_name: row.user_last_name,
                avatar: row.user_avatar,
                rating: row.user_rating,
                feedbacks_number: row.user_feedbacks_number,
                balance: row.user_balance,
                email: None,
            },
            number_feedbacks: row.number_feedbacks,
            is_viewed: row.is_viewed != 0,
            is_favorite: row.is_favorite != 0,
        })
        .collect();

    let pages = if total == 0 {
        1
    } else {
        (total + per_page - 1) / per_page
    };

    Ok(Json(json!({
        "items": items,
        "total": total,
        "page": page,
        "per_page": per_page,
        "pages": pages,
    })))
}
