use laravel::auth::social::Provider;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::db;
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::Serialize;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub first_name: String,
    pub last_name: Option<String>,
    pub nickname: Option<String>,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    pub avatar: Option<String>,
    #[default]
    pub balance: i64,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub provider: Option<Provider>,
    pub provider_id: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, db::FromRow)]
pub struct UserPublic {
    pub id: i64,
    pub first_name: String,
    pub last_name: Option<String>,
    pub avatar: Option<String>,
    pub rating: Option<f64>,
    pub feedbacks_number: i64,
    pub balance: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

pub async fn user_public(id: i64, include_email: bool) -> laravel::Result<Option<UserPublic>> {
    let mut user = db::query!(
        r#"
        SELECT
            u.id,
            u.first_name,
            u.last_name,
            u.avatar,
            NULL AS email,
            u.balance,
            (SELECT ROUND(AVG(f.estimation), 2)
               FROM feedbacks f JOIN posts p ON p.id = f.post_id
              WHERE p.user_id = u.id) AS rating,
            (SELECT COALESCE(SUM(c), 0)
               FROM (
                   SELECT COUNT(DISTINCT f.user_id) AS c
                     FROM feedbacks f JOIN posts p ON p.id = f.post_id
                    WHERE p.user_id = u.id
                    GROUP BY p.id
               )) AS feedbacks_number
        FROM users u
        WHERE u.id = {id}
        "#
    )
    .select_one_as::<UserPublic>()
    .await?;

    if include_email {
        if let Some(ref mut profile) = user {
            profile.email = db::query!("SELECT email FROM users WHERE id = {id}")
                .scalar::<String>()
                .await?;
        }
    }

    Ok(user)
}

pub async fn generate_nickname(source: &str) -> laravel::Result<String> {
    let base: String = source
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_string();
    let base = if base.is_empty() {
        "user".to_string()
    } else {
        base
    };

    let mut nickname = base.clone();
    let mut suffix = 2;
    loop {
        let exists = db::query!("SELECT id FROM users WHERE nickname = {nickname}")
            .scalar::<i64>()
            .await?
            .is_some();
        if !exists {
            return Ok(nickname);
        }
        nickname = format!("{base}_{suffix}");
        suffix += 1;
    }
}
