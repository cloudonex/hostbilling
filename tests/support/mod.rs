use app::seeders;
use laravel::db;
use laravel::testing::prelude::*;

#[allow(dead_code)] // Each test file compiles this module separately; not all of them use every helper.
/// Seeds the demo catalog and returns the id of the visitor's open cart after ordering `plan`.
pub async fn cart_with_plan(app: &Application, plan: &str) -> laravel::Result<String> {
    app.seed(seeders::database).await;
    app.get(format!("/order/{plan}"))
        .await
        .assert_redirect_contains("/cart/");

    let id: Option<String> = db::query!("SELECT id::text FROM carts ORDER BY created_at DESC LIMIT 1")
        .scalar()
        .await?;

    Ok(id.expect("a cart"))
}

#[allow(dead_code)] // Each test file compiles this module separately; not all of them use every helper.
pub async fn first_item_key(cart: &str) -> laravel::Result<String> {
    let key: Option<String> = db::query!("SELECT items->0->>'key' FROM carts WHERE id = {cart}::uuid")
        .scalar()
        .await?;

    Ok(key.expect("an item"))
}
