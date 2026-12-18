use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::handlers::{auth, favorites, feedbacks, messages, orders, posts, social, users};

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

pub fn routes(route: &mut Router) {
    route.get("/", health);
    route.post("/user/register", auth::register);
    route.post("/auth/signin", auth::signin);
    route.post("/auth/logout", auth::logout);
    route.get("/user/logout", auth::logout);
    route.get("/auth/{provider}/redirect", social::redirect);
    route.get("/auth/{provider}/callback", social::callback);

    route.get("/posts/by_category", posts::by_category);
    route.get("/posts/search", posts::search);
    route.get("/posts/{post}", posts::show);
    route.get("/feedbacks/{post}", feedbacks::index);
    route.get("/orders", orders::index);
    route.post("/messages", messages::store);

    route.middleware(Authenticate).group(|route| {
        route.get("/user/profile", users::show);
        route.post("/posts", posts::store);
        route.put("/posts/{post}", posts::update);
        route.delete("/posts/{post}", posts::destroy);
        route.post("/posts/{post}/favorite", favorites::toggle_post);
        route.post("/posts/feedback/{post}", feedbacks::store);
        route.post("/orders/{order}/favorite", favorites::toggle_order);
    });

    route.fallback(async || laravel::abort(404));
}
