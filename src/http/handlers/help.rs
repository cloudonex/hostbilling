//! The public help centre.

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::session::Session;

use crate::actions::help::{self, Reader};
use crate::models::User;

/// How many results a search page shows.
const RESULTS: i64 = 30;

#[laravel::query]
pub struct HelpSearch {
    pub q: Option<String>,
}

pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let reader = reader(&auth).await?;
    let categories = help::categories(reader).await?;
    let promoted = help::promoted(reader).await?;

    Ok(inertia::render("Help/Index", props! { categories, promoted }))
}

pub async fn category(auth: Auth<User>, Params(slug): Params<String>) -> laravel::Result<Page> {
    let reader = reader(&auth).await?;
    let category = help::category(&slug).await?.or_abort(404)?;
    let sections = help::sections(category.id, reader).await?;
    let categories = help::categories(reader).await?;

    Ok(inertia::render(
        "Help/Category",
        props! { category, sections, categories },
    ))
}

pub async fn article(auth: Auth<User>, session: Session, Params(slug): Params<String>) -> laravel::Result<Page> {
    let user = auth.user().await?;
    let reader = Reader::of(user.as_ref()).await?;
    let article = help::article(&slug, reader).await?.or_abort(404)?;
    let trail = help::trail(article.section_id).await?;
    let related = help::siblings(&article, reader).await?;
    let vote = match voter(user.as_ref(), &session, false) {
        Some(voter) => help::vote_of(article.id, &voter).await?,
        None => None,
    };
    if !user.as_ref().is_some_and(User::is_admin) && article.published {
        help::record_view(article.id).await?;
    }
    let summary = article.summary();

    Ok(inertia::render(
        "Help/Article",
        props! { article, trail, related, vote, summary },
    ))
}

pub async fn search(auth: Auth<User>, Query(search): Query<HelpSearch>) -> laravel::Result<Page> {
    let reader = reader(&auth).await?;
    let q = search
        .q
        .unwrap_or_default()
        .trim()
        .chars()
        .take(120)
        .collect::<String>();
    let results = help::search(&q, reader, RESULTS).await?;
    let terms = help::terms(&q);

    Ok(inertia::render("Help/Search", props! { q, results, terms }))
}

pub async fn reader(auth: &Auth<User>) -> laravel::Result<Reader> {
    Reader::of(auth.user().await?.as_ref()).await
}

/// Who a vote belongs to: the signed-in user, or a random key kept in the visitor's session.
pub fn voter(user: Option<&User>, session: &Session, create: bool) -> Option<String> {
    const KEY: &str = "help_voter";
    if let Some(user) = user {
        return Some(format!("user:{}", user.id));
    }
    if let Some(key) = session.get::<String>(KEY) {
        return Some(format!("visitor:{key}"));
    }
    create.then(|| {
        let key = laravel::str::random(32);
        session.put(KEY, key.clone());
        format!("visitor:{key}")
    })
}
