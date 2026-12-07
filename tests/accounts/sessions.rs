use app::modules::accounts::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn moderators_log_in_with_their_password(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/login")
        .json(json!({ "email": admin.email, "password": "password" }))
        .await
        .assert_redirect_to("/admin/reports")
        .assert_authenticated_as(&admin);

    app.post("/login")
        .json(json!({ "email": admin.email, "password": "wrong" }))
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn moderators_log_out(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/logout")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}
