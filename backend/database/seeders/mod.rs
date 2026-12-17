use laravel::db;
use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;
use serde::Deserialize;

use crate::models::{File, Order, Post, User};

#[derive(Deserialize)]
struct SeedPost {
    title: String,
    description: String,
    #[serde(rename = "type")]
    post_type: String,
    images: Vec<String>,
    min_price: i64,
    max_price: i64,
}

#[derive(Deserialize)]
struct SeedOrder {
    title: String,
    description: String,
    category: String,
    min_price: i64,
    max_price: i64,
    number_feedbacks: i64,
}

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let user_count = db::query!("SELECT COUNT(*) FROM users")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    if user_count == 0 {
        create!(User {
            first_name: "Test",
            last_name: "User",
            nickname: "test",
            email: "test@example.com",
            password: "password123",
            balance: 5000,
        })
        .await?;
    }

    let owner_id = db::query!("SELECT id FROM users ORDER BY id LIMIT 1")
        .scalar::<i64>()
        .await?
        .or_abort(500)?;

    let post_count = db::query!("SELECT COUNT(*) FROM posts")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    if post_count == 0 {
        let seed_posts: Vec<SeedPost> =
            serde_json::from_str(include_str!("../../seed/posts.json"))
                .map_err(|error| laravel::Error::msg(error.to_string()))?;

        for post in seed_posts {
            let created = create!(Post {
                title: &post.title,
                description: &post.description,
                post_type: &post.post_type,
                min_price: post.min_price,
                max_price: post.max_price,
                user_id: owner_id,
            })
            .await?;

            for url in &post.images {
                create!(File {
                    fileable_type: "post",
                    fileable_id: created.id,
                    url: url.as_str(),
                })
                .await?;
            }
        }
    }

    let order_count = db::query!("SELECT COUNT(*) FROM orders")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    if order_count == 0 {
        let seed_orders: Vec<SeedOrder> =
            serde_json::from_str(include_str!("../../seed/orders.json"))
                .map_err(|error| laravel::Error::msg(error.to_string()))?;

        for order in seed_orders {
            create!(Order {
                title: &order.title,
                description: &order.description,
                category: &order.category,
                min_price: order.min_price,
                max_price: order.max_price,
                user_id: owner_id,
                number_feedbacks: order.number_feedbacks,
            })
            .await?;
        }
    }

    Ok(())
}
