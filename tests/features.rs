use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn switched_off_features_disappear_until_switched_back_on(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let client = User::factory().create().await?;
    let off = json!({
        "affiliates": false, "quotes": false, "tickets": true, "help": false, "announcements": true, "credit": true,
    });

    app.put("/admin/settings/features")
        .acting_as(&admin)
        .json(off)
        .await
        .assert_redirect_to("/admin/settings/features");

    app.get("/admin/affiliates").acting_as(&admin).await.assert_not_found();
    app.get("/admin/quotes").acting_as(&admin).await.assert_not_found();
    app.get("/client/affiliate").acting_as(&client).await.assert_not_found();
    app.get("/help").await.assert_not_found();
    app.get("/client/tickets").acting_as(&client).await.assert_ok();
    app.get("/client")
        .acting_as(&client)
        .await
        .assert_inertia()
        .equals("features.quotes", json!(false))
        .equals("features.affiliates", json!(false))
        .equals("features.tickets", json!(true));

    let on = json!({
        "affiliates": true, "quotes": true, "tickets": true, "help": true, "announcements": true, "credit": true,
    });
    app.put("/admin/settings/features")
        .acting_as(&admin)
        .json(on)
        .await
        .assert_redirect();
    app.get("/admin/quotes").acting_as(&admin).await.assert_ok();
    app.get("/client/affiliate").acting_as(&client).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn clients_cannot_choose_features(app: Application) -> laravel::Result<()> {
    let client = User::factory().create().await?;

    app.get("/admin/settings/features")
        .acting_as(&client)
        .await
        .assert_not_found();

    Ok(())
}
