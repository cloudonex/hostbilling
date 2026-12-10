use laravel::prelude::*;

use crate::http::handlers::client::{
    account, affiliate, credits, dashboard, domains, downloads, invoice_pdfs, invoices, quote_pdfs, quotes, services,
};
use crate::http::handlers::payments;

pub fn routes(route: &mut Router) {
    route.get("", dashboard::show);
    route.get("/services", services::index);
    route.get("/services/{service}", services::show);
    route.post("/services/{service}/cancellation", services::cancel);
    route.get("/services/{service}/download", downloads::show);
    route.get("/domains", domains::index);
    route.get("/domains/{domain}", domains::show);
    route.put("/domains/{domain}", domains::update);
    route.get("/invoices", invoices::index);
    route.get("/invoices/{invoice}", invoices::show);
    route.get("/invoices/{invoice}/pdf", invoice_pdfs::show);
    route.post("/invoices/{invoice}/credit", invoices::apply_credit);
    route.get("/invoices/{invoice}/pay/{gateway}", payments::create);
    route.post("/credit", credits::store);
    route.get("/quotes", quotes::index);
    route.get("/quotes/{quote}", quotes::show);
    route.get("/quotes/{quote}/pdf", quote_pdfs::show);
    route.post("/quotes/{quote}/response", quotes::respond);
    route.get("/affiliate", affiliate::show);
    route.post("/affiliate", affiliate::store);
    route.post("/affiliate/withdrawal", affiliate::withdraw);
    route.get("/account", account::edit);
    route.put("/account", account::update);
    route.put("/account/password", account::password);
}
