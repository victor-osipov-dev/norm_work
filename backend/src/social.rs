use laravel::auth::social::{self, Driver, Email, Profile, Tokens};
use laravel::http::client;
use serde_json::Value;

pub struct Yandex;

impl Driver for Yandex {
    fn authorize_url(&self) -> String {
        "https://oauth.yandex.ru/authorize".to_owned()
    }

    fn token_url(&self) -> String {
        "https://oauth.yandex.ru/token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["login:email", "login:info", "login:avatar"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        let user: Value = client::get("https://login.yandex.ru/info?format=json")
            .token(tokens.access_token())
            .ensure_successful()
            .await
            .and_then(|response| response.json())
            .map_err(|error| social::Error::Provider(error.to_string()))?;

        let id = user["id"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| user["id"].as_i64().map(|value| value.to_string()))
            .unwrap_or_default();

        let first_name = user["first_name"].as_str().unwrap_or_default();
        let last_name = user["last_name"].as_str().unwrap_or_default();
        let full_name = format!("{first_name} {last_name}").trim().to_string();
        let name = user["display_name"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| (!full_name.is_empty()).then_some(full_name));

        let email_address = user["default_email"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| {
                user["emails"]
                    .as_array()
                    .and_then(|emails| emails.first())
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            });

        let avatar = if user["is_avatar_empty"].as_bool().unwrap_or(true) {
            None
        } else {
            user["avatar_id"]
                .as_str()
                .map(|id| format!("https://avatars.yandex.net/get-yapic/{id}/islands-200"))
        };

        Ok(Profile {
            id,
            name,
            nickname: user["login"].as_str().map(str::to_owned),
            email: email_address.map(|address| Email {
                address,
                verified: true,
            }),
            avatar,
            raw: user,
        })
    }
}
