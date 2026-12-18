use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::config::services::Frontend;
use crate::models::{User, generate_nickname};

pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::redirect(provider)
}

pub async fn callback(
    Params(provider): Params<Provider>,
    auth: Auth<User>,
) -> laravel::Result<Redirect> {
    let frontend = laravel::config().section::<Frontend>().url.clone();

    let profile = match social::user(provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => {
            return Ok(error_redirect(&frontend, "Авторизация отменена"));
        }
        Err(error) => return Err(error.into()),
    };

    let linked = User::first_where(
        User::provider.eq(&profile.provider) & User::provider_id.eq(&profile.id),
    )
    .await?;

    let user = if let Some(user) = linked {
        user
    } else {
        let Some(email) = profile.verified_email().map(str::to_lowercase) else {
            return Ok(error_redirect(&frontend, "Email не подтверждён"));
        };

        if let Some(mut user) = User::first_where(User::email.eq(&email)).await? {
            if user.provider.is_none() {
                update!(user {
                    provider: &profile.provider,
                    provider_id: &profile.id,
                })
                .await?;
            }
            user
        } else {
            let full_name = profile.name.clone().unwrap_or_default();
            let mut parts = full_name.split_whitespace();
            let first_name = parts.next().unwrap_or("Пользователь").to_string();
            let rest: Vec<&str> = parts.collect();
            let last_name = if rest.is_empty() {
                None
            } else {
                Some(rest.join(" "))
            };
            let nickname = generate_nickname(&first_name).await?;
            let password = laravel::str::random(64);

            create!(User {
                first_name: &first_name,
                last_name: last_name,
                nickname: &nickname,
                email: &email,
                password: &password,
                avatar: profile.avatar.clone(),
                email_verified_at: laravel::now(),
                provider: &profile.provider,
                provider_id: &profile.id,
            })
            .await?
        }
    };

    auth.login(&user).remember(true).await?;

    Ok(Redirect::to(format!("{frontend}/profile")))
}

fn error_redirect(frontend: &str, message: &str) -> Redirect {
    Redirect::to(format!(
        "{frontend}/signin?oauth_error={}",
        urlencoding::encode(message)
    ))
}
