use laravel::http::middleware::{LimitUploads, Throttle};
use laravel::prelude::*;

use crate::http::handlers::admin::{
    affiliates, announcements, audit_logs, billing_runs, branding, canned_replies, catalog, clients, custom_code,
    dashboard, domains, feature_settings, help_articles, help_categories, help_sections, invoice_pdfs, invoices,
    localisation, media, media_library, menus, orders, pages, profile, quote_pdfs, quotes, roles, search, servers,
    services, settings, staff, support_settings, tax_settings, ticket_departments, tickets,
};

pub fn routes(route: &mut Router) {
    route.get("", dashboard::show);
    route.post("/billing-run", billing_runs::store);
    route.get("/audit-log", audit_logs::index);

    route.get("/clients", clients::index);
    route.get("/clients/create", clients::create);
    route.post("/clients", clients::store);
    route.get("/clients/{client}", clients::show);
    route.get("/clients/{client}/edit", clients::edit);
    route.put("/clients/{client}", clients::update);
    route.post("/clients/{client}/credit", clients::adjust_credit);
    route.post(
        "/clients/{client}/impersonation",
        crate::http::handlers::impersonation::store,
    );

    route.get("/orders", orders::index);
    route.get("/orders/{order}", orders::show);
    route.post("/orders/{order}/acceptance", orders::accept);
    route.post("/orders/{order}/cancellation", orders::cancel);

    route.get("/services", services::index);
    route.get("/services/{service}", services::show);
    route.put("/services/{service}", services::update);
    route.post("/services/{service}/activation", services::activate);
    route.post("/services/{service}/commands", services::command);

    route.get("/domains", domains::index);
    route.get("/domains/create", domains::create);
    route.post("/domains", domains::store);
    route.get("/domains/{domain}", domains::show);
    route.put("/domains/{domain}", domains::update);

    route.get("/invoices", invoices::index);
    route.get("/invoices/create", invoices::create);
    route.post("/invoices", invoices::store);
    route.get("/invoices/{invoice}", invoices::show);
    route.get("/invoices/{invoice}/pdf", invoice_pdfs::show);
    route.put("/invoices/{invoice}", invoices::update);
    route.post("/invoices/{invoice}/payments", invoices::add_payment);
    route.post("/invoices/{invoice}/reminder", invoices::remind);
    route.get("/payments", invoices::payments);

    route.get("/quotes", quotes::index);
    route.get("/quotes/create", quotes::create);
    route.post("/quotes", quotes::store);
    route.get("/quotes/{quote}", quotes::show);
    route.get("/quotes/{quote}/pdf", quote_pdfs::show);
    route.put("/quotes/{quote}", quotes::update);
    route.delete("/quotes/{quote}", quotes::destroy);
    route.post("/quotes/{quote}/delivery", quotes::send);
    route.post("/quotes/{quote}/invoice", quotes::convert);

    route.get("/products", catalog::products);
    route.post("/groups", catalog::store_group);
    route.put("/groups/{group}", catalog::update_group);
    route.delete("/groups/{group}", catalog::destroy_group);
    route.get("/products/create", catalog::create_product);
    route.post("/products", catalog::store_product);
    route.get("/products/{product}/edit", catalog::edit_product);
    route.put("/products/{product}", catalog::update_product);
    route.delete("/products/{product}", catalog::destroy_product);
    route.get("/tlds", catalog::tlds);
    route.post("/tlds", catalog::store_tld);
    route.delete("/tlds/{tld}", catalog::destroy_tld);
    route.get("/coupons", catalog::coupons);
    route.post("/coupons", catalog::save_coupon);
    route.delete("/coupons/{coupon}", catalog::destroy_coupon);

    route.get("/affiliates", affiliates::index);
    route.put("/affiliates/{affiliate}", affiliates::update);
    route.post("/affiliates/{affiliate}/payouts", affiliates::payout);

    route.get("/pages", pages::index);
    route.get("/pages/create", pages::create);
    route.post("/pages", pages::store);
    route.get("/pages/{page}/edit", pages::edit);
    route.put("/pages/{page}", pages::update);
    route.delete("/pages/{page}", pages::destroy);
    route.get("/announcements", announcements::index);
    route.post("/announcements", announcements::store);
    route.put("/announcements/{announcement}", announcements::update);
    route.delete("/announcements/{announcement}", announcements::destroy);
    route.get("/media", media::index);
    // The ceiling for UPLOAD_MAX_MB; the handler enforces the configured limit with a clear message.
    route
        .post("/media", media::store)
        .middleware(LimitUploads::megabytes(crate::actions::media::MAX_UPLOAD_MB as usize));
    route.put("/media/{media}", media::update);
    route.delete("/media/{media}", media::destroy);
    route.get("/media-library", media_library::index);
    route.get("/media-library/{media}", media_library::show);
    route.permanent_redirect("/content", "/admin/pages");

    route.get("/menus", menus::edit);
    route.put("/menus", menus::update);
    route.get("/branding", branding::edit);
    route.post("/branding", branding::update);

    route.get("/servers", servers::index);
    route.post("/servers", servers::store);
    route.put("/servers/{server}", servers::update);
    route.delete("/servers/{server}", servers::destroy);
    route.post("/servers/{server}/test", servers::test);

    route.get("/settings", settings::edit);
    route.put("/settings", settings::update);
    route.get("/settings/localisation", localisation::edit);
    route.put("/settings/localisation", localisation::update);
    route.get("/settings/tax", tax_settings::edit);
    route.put("/settings/tax", tax_settings::update);
    route.get("/profile", profile::edit);
    route.put("/profile", profile::update);
    route.put("/profile/password", profile::password);
    route.get("/settings/features", feature_settings::edit);
    route.put("/settings/features", feature_settings::update);
    route.get("/settings/custom-code", custom_code::edit);
    route.put("/settings/custom-code", custom_code::update);

    route.get("/tickets", tickets::index);
    route.get("/tickets/create", tickets::create);
    route
        .post("/tickets", tickets::store)
        .middleware(LimitUploads::megabytes(crate::actions::tickets::MAX_UPLOAD_MB));
    route.get("/tickets/{ticket}", tickets::show);
    route.put("/tickets/{ticket}", tickets::update);
    route.delete("/tickets/{ticket}", tickets::destroy);
    route
        .post("/tickets/{ticket}/replies", tickets::reply)
        .middleware(LimitUploads::megabytes(crate::actions::tickets::MAX_UPLOAD_MB));
    route.get("/tickets/{ticket}/attachments/{attachment}", tickets::attachment);
    route.get("/ticket-departments", ticket_departments::index);
    route.post("/ticket-departments", ticket_departments::store);
    route.put("/ticket-departments/{department}", ticket_departments::update);
    route.delete("/ticket-departments/{department}", ticket_departments::destroy);
    route.put("/support-settings", support_settings::update);
    route.get("/canned-replies", canned_replies::index);
    route.post("/canned-replies", canned_replies::store);
    route.put("/canned-replies/{reply}", canned_replies::update);
    route.delete("/canned-replies/{reply}", canned_replies::destroy);

    route
        .get("/search", search::index)
        .middleware(Throttle::per_minute(120).bucket("admin-search"));

    route.get("/help-articles", help_articles::index);
    route.get("/help-articles/create", help_articles::create);
    route.post("/help-articles", help_articles::store);
    route.get("/help-articles/{article}/edit", help_articles::edit);
    route.put("/help-articles/{article}", help_articles::update);
    route.delete("/help-articles/{article}", help_articles::destroy);
    route.get("/help-categories", help_categories::index);
    route.post("/help-categories", help_categories::store);
    route.put("/help-categories/{category}", help_categories::update);
    route.delete("/help-categories/{category}", help_categories::destroy);
    route.post("/help-sections", help_sections::store);
    route.put("/help-sections/{section}", help_sections::update);
    route.delete("/help-sections/{section}", help_sections::destroy);

    route.get("/staff", staff::index);
    route.get("/staff/create", staff::create);
    route.post("/staff", staff::store);
    route.get("/staff/{member}/edit", staff::edit);
    route.put("/staff/{member}", staff::update);
    route.get("/roles", roles::index);
    route.get("/roles/create", roles::create);
    route.post("/roles", roles::store);
    route.get("/roles/{role}/edit", roles::edit);
    route.put("/roles/{role}", roles::update);
    route.delete("/roles/{role}", roles::destroy);
}
