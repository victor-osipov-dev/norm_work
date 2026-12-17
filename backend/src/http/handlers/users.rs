use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::models::{User, UserPublic, user_public};

pub async fn show(user: Authenticated<User>) -> laravel::Result<Json<UserPublic>> {
    let profile = user_public(user.id, true).await?.or_abort(404)?;

    Ok(Json(profile))
}
