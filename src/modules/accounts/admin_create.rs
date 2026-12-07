use laravel::console::{Console, command};
use laravel::model::{create, update};

use crate::modules::accounts::User;

/// Create a moderator account, or give an existing user moderator rights.
#[command("admin:create")]
async fn admin_create(console: &mut Console) -> laravel::Result<()> {
    let email = console
        .ask("Adresse e-mail")
        .required(true)
        .await?
        .trim()
        .to_lowercase();

    if let Some(mut user) = User::query().filter(User::email.eq(&email)).first().await? {
        update!(user { is_admin: true }).await?;
        console.success(format!("{email} peut maintenant modérer les signalements."));
        return Ok(());
    }

    let name = console.ask("Nom").required(true).await?;
    let password = console.password("Mot de passe").required(true).await?;

    create!(User {
        name: &name,
        email: &email,
        password: &password,
        is_admin: true,
    })
    .await?;

    console.success(format!("Compte modérateur {email} créé. Connecte-toi sur /login."));

    Ok(())
}
