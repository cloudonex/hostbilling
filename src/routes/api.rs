use laravel::prelude::*;

use crate::http::handlers::payments;

pub fn routes(route: &mut Router) {
    route.post("/webhooks/stripe", payments::stripe_webhook);
}
