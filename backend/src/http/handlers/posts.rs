use std::collections::BTreeMap;

use laravel::auth::{Auth, Authenticated};
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Valid, invalid};
use serde::Serialize;
use serde_json::{Value, json};

use crate::models::{Post, User, UserPublic};

pub const CATEGORIES: [&str; 6] = [
    "programming",
    "design",
    "video/audio",
    "texts",
    "marketing",
    "seo",
];

#[derive(Debug, Serialize)]
pub struct PostDto {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub images: Vec<String>,
    #[serde(rename = "type")]
    pub post_type: String,
    pub min_price: i64,
    pub max_price: i64,
    pub user: UserPublic,
    pub rating: Option<f64>,
    pub feedbacks_number: i64,
    pub is_favorite: bool,
}

#[derive(Debug, db::FromRow)]
struct PostRow {
    id: i64,
    title: String,
    description: String,
    post_type: String,
    min_price: i64,
    max_price: i64,
    user_id: i64,
    rating: Option<f64>,
    feedbacks_number: i64,
    user_first_name: String,
    user_last_name: Option<String>,
    user_avatar: Option<String>,
    user_balance: i64,
    user_rating: Option<f64>,
    user_feedbacks_number: i64,
    is_favorite: i64,
}

async fn hydrate(row: PostRow) -> laravel::Result<PostDto> {
    let post_id = row.id;
    let images = db::query!(
        "SELECT url FROM files WHERE fileable_type = 'post' AND fileable_id = {post_id} ORDER BY id"
    )
    .select_as::<String>()
    .await?;

    Ok(PostDto {
        id: row.id,
        title: row.title,
        description: row.description,
        images,
        post_type: row.post_type,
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
        rating: row.rating,
        feedbacks_number: row.feedbacks_number,
        is_favorite: row.is_favorite != 0,
    })
}

async fn load_dto(post_id: i64, viewer_id: i64) -> laravel::Result<Option<PostDto>> {
    let row = db::query!(
        r#"
        SELECT
            p.id,
            p.title,
            p.description,
            p.type AS post_type,
            p.min_price,
            p.max_price,
            p.user_id,
            (SELECT ROUND(AVG(f.estimation), 2) FROM feedbacks f WHERE f.post_id = p.id) AS rating,
            (SELECT COUNT(DISTINCT f.user_id) FROM feedbacks f WHERE f.post_id = p.id) AS feedbacks_number,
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
               )) AS user_feedbacks_number,
            EXISTS(
                SELECT 1 FROM favorites fav
                 WHERE fav.post_id = p.id AND fav.user_id = {viewer_id}
            ) AS is_favorite
        FROM posts p
        JOIN users u ON u.id = p.user_id
        WHERE p.id = {post_id}
        "#
    )
    .select_one_as::<PostRow>()
    .await?;

    match row {
        Some(row) => Ok(Some(hydrate(row).await?)),
        None => Ok(None),
    }
}

pub async fn by_category(auth: Auth<User>) -> laravel::Result<Json<BTreeMap<String, Vec<PostDto>>>> {
    let viewer_id = auth.user().await?.map(|user| user.id).unwrap_or(0);
    let mut result = BTreeMap::new();

    for category in CATEGORIES {
        let rows = db::query!(
            r#"
            SELECT
                p.id,
                p.title,
                p.description,
                p.type AS post_type,
                p.min_price,
                p.max_price,
                p.user_id,
                (SELECT ROUND(AVG(f.estimation), 2) FROM feedbacks f WHERE f.post_id = p.id) AS rating,
                (SELECT COUNT(DISTINCT f.user_id) FROM feedbacks f WHERE f.post_id = p.id) AS feedbacks_number,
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
                   )) AS user_feedbacks_number,
                EXISTS(
                    SELECT 1 FROM favorites fav
                     WHERE fav.post_id = p.id AND fav.user_id = {viewer_id}
                ) AS is_favorite
            FROM posts p
            JOIN users u ON u.id = p.user_id
            WHERE p.type = {category}
            ORDER BY p.id
            LIMIT 8
            "#
        )
        .select_as::<PostRow>()
        .await?;

        let mut posts = Vec::with_capacity(rows.len());
        for row in rows {
            posts.push(hydrate(row).await?);
        }
        result.insert(category.to_string(), posts);
    }

    Ok(Json(result))
}

pub fn parse_category_filter(value: Option<String>) -> laravel::Result<String> {
    let Some(raw) = value else {
        return Ok(CATEGORIES.join(","));
    };

    let mut selected: Vec<&str> = Vec::new();
    for part in raw.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if !CATEGORIES.contains(&part) {
            laravel::abort!(422, "Недопустимая категория");
        }
        if !selected.contains(&part) {
            selected.push(part);
        }
    }

    if selected.is_empty() {
        Ok(CATEGORIES.join(","))
    } else {
        Ok(selected.join(","))
    }
}

#[laravel::query]
pub struct PostFilters {
    pub query: Option<String>,
    pub min_price: Option<i64>,
    pub max_price: Option<i64>,
    pub category: Option<String>,
    #[default = 1]
    pub page: i64,
    #[default = 20]
    pub per_page: i64,
}

pub async fn search(
    Query(filters): Query<PostFilters>,
    auth: Auth<User>,
) -> laravel::Result<Json<Vec<PostDto>>> {
    let viewer_id = auth.user().await?.map(|user| user.id).unwrap_or(0);
    let query = filters.query.unwrap_or_default().trim().to_string();
    if query.chars().count() > 200 {
        laravel::abort!(422, "Поисковый запрос слишком длинный");
    }

    let category_filter = parse_category_filter(filters.category)?;

    let page = filters.page.max(1);
    let per_page = filters.per_page.clamp(1, 100);
    let offset = (page - 1) * per_page;
    let like = format!("%{}%", query.to_lowercase());
    let min_price = filters.min_price;
    let max_price = filters.max_price;

    let rows = db::query!(
        r#"
        SELECT
            p.id,
            p.title,
            p.description,
            p.type AS post_type,
            p.min_price,
            p.max_price,
            p.user_id,
            (SELECT ROUND(AVG(f.estimation), 2) FROM feedbacks f WHERE f.post_id = p.id) AS rating,
            (SELECT COUNT(DISTINCT f.user_id) FROM feedbacks f WHERE f.post_id = p.id) AS feedbacks_number,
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
               )) AS user_feedbacks_number,
            EXISTS(
                SELECT 1 FROM favorites fav
                 WHERE fav.post_id = p.id AND fav.user_id = {viewer_id}
            ) AS is_favorite
        FROM posts p
        JOIN users u ON u.id = p.user_id
        WHERE ({query} = '' OR LOWER(p.title) LIKE {like} OR LOWER(p.description) LIKE {like})
          AND instr(',' || {category_filter} || ',', ',' || p.type || ',') > 0
          AND ({min_price} IS NULL OR p.max_price >= {min_price})
          AND ({max_price} IS NULL OR p.min_price <= {max_price})
        ORDER BY p.id
        LIMIT {per_page} OFFSET {offset}
        "#
    )
    .select_as::<PostRow>()
    .await?;

    let mut posts = Vec::with_capacity(rows.len());
    for row in rows {
        posts.push(hydrate(row).await?);
    }

    Ok(Json(posts))
}

pub async fn show(post: Post, auth: Auth<User>) -> laravel::Result<Json<PostDto>> {
    let viewer_id = auth.user().await?.map(|user| user.id).unwrap_or(0);
    let dto = load_dto(post.id, viewer_id).await?.or_abort(404)?;

    Ok(Json(dto))
}

#[laravel::input]
#[validate(authenticated)]
pub struct PostInput {
    #[validate(required, min_length(3), max_length(200))]
    pub title: String,
    #[validate(required, max_length(10000))]
    pub description: String,
    #[serde(rename = "type")]
    #[validate(required)]
    pub post_type: String,
    #[validate(required, min_value(0))]
    pub min_price: i64,
    #[validate(required, min_value(0))]
    pub max_price: i64,
    #[serde(default)]
    #[validate(max_items(10))]
    pub images: Vec<String>,
}

fn validate_post(form: &PostInput) -> laravel::Result<()> {
    if !CATEGORIES.contains(&form.post_type.as_str()) {
        invalid!(post_type => "Недопустимая категория.");
    }
    if form.max_price < form.min_price {
        invalid!(max_price => "Максимальная цена не может быть меньше минимальной.");
    }
    for image in &form.images {
        if image.chars().count() > 500 {
            invalid!(images => "Слишком длинная ссылка на изображение.");
        }
    }
    Ok(())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<PostInput>,
) -> laravel::Result<(StatusCode, Json<PostDto>)> {
    validate_post(&form)?;

    let post = create!(Post {
        title: &form.title,
        description: &form.description,
        post_type: &form.post_type,
        min_price: form.min_price,
        max_price: form.max_price,
        user_id: user.id,
    })
    .await?;

    let post_id = post.id;
    for url in &form.images {
        db::query!(
            "INSERT INTO files (fileable_type, fileable_id, url) VALUES ('post', {post_id}, {url})"
        )
        .insert()
        .await?;
    }

    let dto = load_dto(post_id, user.id).await?.or_abort(500)?;

    Ok((StatusCode::CREATED, Json(dto)))
}

pub async fn update(
    post: Post,
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<PostInput>,
) -> laravel::Result<Json<PostDto>> {
    if post.user_id != user.id {
        laravel::abort!(403, "Вы можете редактировать только свои посты");
    }
    validate_post(&form)?;

    let mut post = post;
    update!(post {
        title: &form.title,
        description: &form.description,
        post_type: &form.post_type,
        min_price: form.min_price,
        max_price: form.max_price,
    })
    .await?;

    let post_id = post.id;
    db::query!("DELETE FROM files WHERE fileable_type = 'post' AND fileable_id = {post_id}")
        .delete()
        .await?;
    for url in &form.images {
        db::query!(
            "INSERT INTO files (fileable_type, fileable_id, url) VALUES ('post', {post_id}, {url})"
        )
        .insert()
        .await?;
    }

    let dto = load_dto(post_id, user.id).await?.or_abort(500)?;

    Ok(Json(dto))
}

pub async fn destroy(
    post: Post,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Json<Value>> {
    if post.user_id != user.id {
        laravel::abort!(403, "Вы можете удалять только свои посты");
    }

    let post_id = post.id;
    db::query!("DELETE FROM files WHERE fileable_type = 'post' AND fileable_id = {post_id}")
        .delete()
        .await?;
    post.delete().await?;

    Ok(Json(json!({ "message": "Пост удалён" })))
}
