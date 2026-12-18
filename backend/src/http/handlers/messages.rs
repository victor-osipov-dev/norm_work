use laravel::auth::Auth;
use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::Valid;
use serde_json::{Value, json};

use crate::models::{ContactMessage, User, user_public};

#[laravel::input]
#[validate(anyone)]
pub struct MessageInput {
    #[validate(max_length(100))]
    pub name: Option<String>,
    #[validate(max_length(200))]
    pub email: Option<String>,
    #[validate(required, max_length(3000))]
    pub message: String,
    #[validate(max_length(20))]
    pub target_type: Option<String>,
    pub target_id: Option<i64>,
}

pub async fn store(
    auth: Auth<User>,
    Valid(form): Valid<MessageInput>,
) -> laravel::Result<(StatusCode, Json<Value>)> {
    let message = form.message.trim().to_string();
    if message.is_empty() {
        laravel::abort!(422, "Введите сообщение");
    }

    let requested_type = form
        .target_type
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    let target_type = if requested_type.is_empty() {
        "support".to_string()
    } else {
        requested_type
    };
    let name_input = form.name.unwrap_or_default().trim().to_string();
    let email_input = form.email.unwrap_or_default().trim().to_string();
    let target_id_input = form.target_id;
    let current_user = auth.user().await?;

    let (name, email, user_id, target_id) = match target_type.as_str() {
        "support" => {
            if let Some(user) = current_user {
                let profile = user_public(user.id, true).await?.or_abort(500)?;
                let full_name = format!(
                    "{} {}",
                    profile.first_name,
                    profile.last_name.unwrap_or_default()
                )
                .trim()
                .to_string();
                (
                    full_name,
                    profile.email.unwrap_or(user.email),
                    user.id,
                    0,
                )
            } else {
                if name_input.is_empty() {
                    laravel::abort!(422, "Укажите имя");
                }
                if !email_input.contains('@') || email_input.len() < 3 {
                    laravel::abort!(422, "Укажите корректный email");
                }
                (name_input, email_input, 0, 0)
            }
        }
        "order" | "post" => {
            let Some(user) = current_user else {
                laravel::abort!(401, "Требуется авторизация");
            };
            let Some(id) = target_id_input else {
                laravel::abort!(422, "Не указан объект обращения");
            };
            if id < 1 {
                laravel::abort!(422, "Не указан объект обращения");
            }

            let exists = if target_type == "order" {
                db::query!("SELECT id FROM orders WHERE id = {id}")
                    .scalar::<i64>()
                    .await?
                    .is_some()
            } else {
                db::query!("SELECT id FROM posts WHERE id = {id}")
                    .scalar::<i64>()
                    .await?
                    .is_some()
            };

            if !exists {
                if target_type == "order" {
                    laravel::abort!(404, "Заказ не найден");
                }
                laravel::abort!(404, "Объявление не найдено");
            }

            let profile = user_public(user.id, true).await?.or_abort(500)?;
            let full_name = format!(
                "{} {}",
                profile.first_name,
                profile.last_name.unwrap_or_default()
            )
            .trim()
            .to_string();
            (
                full_name,
                profile.email.unwrap_or(user.email),
                user.id,
                id,
            )
        }
        _ => laravel::abort!(422, "Неизвестный тип обращения"),
    };

    create!(ContactMessage {
        name: &name,
        email: &email,
        user_id,
        target_type: &target_type,
        target_id,
        message: &message,
    })
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "message": "Сообщение отправлено" })),
    ))
}
