use laravel::console::{Console, command};
use laravel::hash::Password;
use laravel::model::{create, update};

use crate::actions::renewals;
use crate::models::User;

/// Create renewal invoices and suspend overdue services...
#[command("billing:run")]
async fn billing_run(console: &mut Console) -> laravel::Result<()> {
    let summary = renewals::run().await?;

    console.line(format!(
        "{} renewal invoice(s) created, {} overdue service(s) queued for suspension.",
        summary.invoices, summary.suspended
    ));

    Ok(())
}

/// Create an administrator, or promote an existing account and reset its password...
#[command("admin:create")]
async fn admin_create(
    /// The administrator's email address.
    email: String,
    /// The administrator's name.
    #[arg(long)]
    name: Option<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    let password: String = console
        .password("Choose a password (at least 10 characters)")
        .required(true)
        .await?;
    if password.len() < 10 {
        console.error("Use at least 10 characters.");
        return Ok(());
    }
    let email = email.trim().to_lowercase();
    let password = Password::from(password.as_str());
    let administrator = crate::support::permissions::administrator_role().await?;

    match User::query().filter(User::email.eq(email.as_str())).first().await? {
        Some(mut user) => {
            update!(user {
                role: "admin",
                staff_role_id: Some(administrator),
                password: &password
            })
            .await?;
            console.line(format!("{email} is now an administrator."));
        }
        None => {
            create!(User {
                name: name.unwrap_or_else(|| "Administrator".into()),
                email: &email,
                password: &password,
                role: "admin",
                staff_role_id: Some(administrator),
                email_verified_at: laravel::now(),
            })
            .await?;
            console.line(format!("Administrator {email} created."));
        }
    }

    Ok(())
}
