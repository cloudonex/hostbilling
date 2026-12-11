use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    auth, cart_coupons, cart_domains, cart_items, carts, checkouts, domains, help, help_suggestions, help_votes,
    impersonation, locale, payments, setup, site,
};
use crate::http::middleware::{require_admin, track_affiliate};

pub fn routes(route: &mut Router) {
    route.middleware(track_affiliate).group(|route| {
        route.get("/", site::home);
        route.get("/hosting/{group}", site::group);
        route.get("/store/{group}", site::group);
        route.get("/domains", domains::index);
        route.get("/announcements", site::announcements);
        route.get("/announcements/{announcement}", site::announcement);

        route.get("/help", help::index);
        route.get("/help/search", help::search);
        route
            .get("/help/suggestions", help_suggestions::index)
            .middleware(Throttle::per_minute(60).bucket("help-suggestions"));
        route.get("/help/categories/{category}", help::category);
        route.get("/help/articles/{article}", help::article);
        route
            .post("/help/articles/{article}/votes", help_votes::store)
            .middleware(Throttle::per_minute(20).bucket("help-votes"));

        route.get("/order/{product}", carts::order);
        route.get("/cart", carts::current);
        route.post("/cart/domains", cart_domains::store);
        route.get("/cart/{cart}", carts::show);
        route.put("/cart/{cart}/items/{item}", cart_items::update);
        route.delete("/cart/{cart}/items/{item}", cart_items::destroy);
        route.post("/cart/{cart}/coupon", cart_coupons::store);
        route.delete("/cart/{cart}/coupon", cart_coupons::destroy);
        route
            .post("/cart/{cart}/checkout", checkouts::store)
            .middleware(Throttle::per_minute(10).bucket("checkout"));
    });

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::login);
        route.post("/login", auth::authenticate);
        route.get("/admin/login", auth::admin_login);
        route.post("/admin/login", auth::authenticate_admin);
        route.get("/register", auth::register);
        route
            .post("/register", auth::store)
            .middleware(Throttle::per_minute(5).bucket("register"));
    });
    route.post("/logout", auth::logout).middleware(Authenticate);
    route
        .delete("/impersonation", impersonation::destroy)
        .middleware(Authenticate);
    route.get("/setup/{token}", setup::show);
    route
        .post("/setup/{token}", setup::store)
        .middleware(Throttle::per_minute(10).bucket("setup"));
    route
        .put("/locale", locale::update)
        .middleware(Throttle::per_minute(30).bucket("locale"));

    route
        .get("/payments/stripe/return", payments::stripe_return)
        .middleware(Authenticate);
    route
        .get("/payments/paypal/return", payments::paypal_return)
        .middleware(Authenticate);

    route.middleware(Authenticate).prefix("/client").group(|route| {
        crate::routes::client::routes(route);
    });

    route
        .middleware(Authenticate)
        .middleware(require_admin)
        .prefix("/admin")
        .group(|route| {
            crate::routes::admin::routes(route);
        });

    route.fallback(site::page).middleware(track_affiliate);
}
