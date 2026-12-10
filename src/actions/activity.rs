use laravel::db;

pub async fn log(user_id: Option<i64>, actor_id: Option<i64>, action: &str, description: &str) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO activity_log (user_id, actor_id, action, description)
         VALUES ({user_id}, {actor_id}, {action}, {description})"
    )
    .insert()
    .await?;

    Ok(())
}
