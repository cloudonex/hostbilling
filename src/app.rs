use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, audit_changes, demo_guard, feature_gate, set_locale};
use crate::models::User;
use crate::routes;
use crate::support::audit;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_errors(|errors, _| {
            // Marks responses made for an error, so the audit log leaves out what was refused.
            errors.respond(|mut response, _error, _request| {
                response.extensions_mut().insert(audit::Refused);
                response
            });
        })
        .with_middleware(|middleware, _| {
            // Nginx on the same server terminates TLS: trust its X-Forwarded-* headers so redirects stay on https.
            middleware.trust_proxies(["127.0.0.0/8", "::1/128"]);
            middleware.web(|web| {
                web.append(set_locale);
                web.append(feature_gate);
                web.append(inertia::middleware(HandleInertiaRequests));
                web.append(demo_guard);
                web.append(audit_changes);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
