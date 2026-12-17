use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::Valid;
use serde_json::{Value, json};

use crate::models::{User, generate_nickname, user_public};

#[laravel::input]
#[validate(anyone)]
pub struct RegisterInput {
    #[validate(required, max_length(100))]
    pub first_name: String,
    #[validate(max_length(100))]
    pub last_name: Option<String>,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password)]
    pub password: Password,
}

pub async fn register(
    auth: Auth<User>,
    Valid(form): Valid<RegisterInput>,
) -> laravel::Result<(StatusCode, Json<Value>)> {
    let nickname = generate_nickname(&form.first_name).await?;
    let user = create!(User {
        first_name: &form.first_name,
        last_name: form.last_name.clone(),
        nickname: &nickname,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    let profile = user_public(user.id, true).await?.or_abort(500)?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Пользователь успешно зарегистрирован",
            "user": profile,
        })),
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct SigninInput {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
}

pub async fn signin(
    auth: Auth<User>,
    Valid(form): Valid<SigninInput>,
) -> laravel::Result<Json<Value>> {
    let user = auth.attempt(&form.email, &form.password).await?;
    let profile = user_public(user.id, true).await?.or_abort(500)?;

    Ok(Json(json!({
        "message": "Успешный вход",
        "user": profile,
    })))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Json<Value>> {
    auth.logout().await?;

    Ok(Json(json!({ "message": "Выход выполнен" })))
}
