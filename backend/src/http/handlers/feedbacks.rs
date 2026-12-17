use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::Valid;
use serde_json::{Value, json};

use crate::models::{Feedback, Post, User, UserPublic};

#[derive(db::FromRow)]
struct FeedbackRow {
    id: i64,
    text: String,
    estimation: i64,
    created_at: Timestamp,
    user_id: i64,
    first_name: String,
    last_name: Option<String>,
    avatar: Option<String>,
    user_rating: Option<f64>,
    user_feedbacks_number: i64,
}

pub async fn index(post: Post) -> laravel::Result<Json<Value>> {
    let post_id = post.id;
    let rows = db::query!(
        r#"
        SELECT
            f.id,
            f.text,
            f.estimation,
            f.created_at,
            u.id AS user_id,
            u.first_name,
            u.last_name,
            u.avatar,
            (SELECT ROUND(AVG(f2.estimation), 2)
               FROM feedbacks f2 JOIN posts p2 ON p2.id = f2.post_id
              WHERE p2.user_id = u.id) AS user_rating,
            (SELECT COALESCE(SUM(c), 0)
               FROM (
                   SELECT COUNT(DISTINCT f3.user_id) AS c
                     FROM feedbacks f3 JOIN posts p3 ON p3.id = f3.post_id
                    WHERE p3.user_id = u.id
                    GROUP BY p3.id
               )) AS user_feedbacks_number
        FROM feedbacks f
        JOIN users u ON u.id = f.user_id
        WHERE f.post_id = {post_id}
        ORDER BY f.id
        "#
    )
    .select_as::<FeedbackRow>()
    .await?;

    struct Group {
        user: UserPublic,
        data: Vec<Value>,
    }

    let mut order = Vec::new();
    let mut groups: HashMap<i64, Group> = HashMap::new();

    for row in rows {
        let group = groups.entry(row.user_id).or_insert_with(|| {
            order.push(row.user_id);
            Group {
                user: UserPublic {
                    id: row.user_id,
                    first_name: row.first_name.clone(),
                    last_name: row.last_name.clone(),
                    avatar: row.avatar.clone(),
                    rating: row.user_rating,
                    feedbacks_number: row.user_feedbacks_number,
                    balance: 0,
                    email: None,
                },
                data: Vec::new(),
            }
        });

        group.data.push(json!({
            "id": row.id,
            "text": row.text,
            "estimation": row.estimation,
            "files": [],
            "created_at": row.created_at,
        }));
    }

    let result: Vec<Value> = order
        .into_iter()
        .filter_map(|user_id| {
            groups.remove(&user_id).map(|group| {
                json!({
                    "user": group.user,
                    "data": group.data,
                })
            })
        })
        .collect();

    Ok(Json(Value::Array(result)))
}

#[laravel::input]
#[validate(authenticated)]
pub struct FeedbackInput {
    #[validate(required, max_length(2000))]
    pub text: String,
    #[validate(required, min_value(1), max_value(5))]
    pub estimation: i64,
}

pub async fn store(
    post: Post,
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<FeedbackInput>,
) -> laravel::Result<(StatusCode, Json<Value>)> {
    if post.user_id == user.id {
        laravel::abort!(400, "Нельзя оставить отзыв на собственный пост");
    }

    create!(Feedback {
        text: &form.text,
        estimation: form.estimation,
        post_id: post.id,
        user_id: user.id,
    })
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "message": "Отзыв успешно добавлен" })),
    ))
}
