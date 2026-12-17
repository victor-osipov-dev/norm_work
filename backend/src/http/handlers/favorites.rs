use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Order, Post, User};

pub async fn toggle_post(
    post: Post,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Json<Value>> {
    let post_id = post.id;
    let user_id = user.id;
    let exists = db::query!(
        "SELECT id FROM favorites WHERE user_id = {user_id} AND post_id = {post_id}"
    )
    .scalar::<i64>()
    .await?
    .is_some();

    let is_favorite = if exists {
        db::query!(
            "DELETE FROM favorites WHERE user_id = {user_id} AND post_id = {post_id}"
        )
        .delete()
        .await?;
        false
    } else {
        db::query!(
            "INSERT INTO favorites (user_id, post_id) VALUES ({user_id}, {post_id})"
        )
        .insert()
        .await?;
        true
    };

    Ok(Json(json!({ "is_favorite": is_favorite })))
}

pub async fn toggle_order(
    order: Order,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Json<Value>> {
    let order_id = order.id;
    let user_id = user.id;
    let exists = db::query!(
        "SELECT id FROM order_favorites WHERE user_id = {user_id} AND order_id = {order_id}"
    )
    .scalar::<i64>()
    .await?
    .is_some();

    let is_favorite = if exists {
        db::query!(
            "DELETE FROM order_favorites WHERE user_id = {user_id} AND order_id = {order_id}"
        )
        .delete()
        .await?;
        false
    } else {
        db::query!(
            "INSERT INTO order_favorites (user_id, order_id) VALUES ({user_id}, {order_id})"
        )
        .insert()
        .await?;
        true
    };

    Ok(Json(json!({ "is_favorite": is_favorite })))
}
