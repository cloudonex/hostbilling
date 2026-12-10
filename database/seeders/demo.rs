//! The public demo: CloudOnex, a hosting company with a year of customers, billing and support behind it.
//! Dates are relative to today, so the demo looks current whenever `demo:reset` runs.

use laravel::db::{self, seeder};
use laravel::model::create;
use serde_json::json;

use crate::config::demo;
use crate::models::User;
use crate::support::numbers;
use crate::support::settings::{self, Settings};

/// A small, fixed random sequence, so every reset builds the same demo.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: i32) -> i32 {
        (self.next() % n.max(1) as u64) as i32
    }

    fn chance(&mut self, percent: i32) -> bool {
        self.below(100) < percent
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len() as i32) as usize]
    }
}

/// name, company, domain stem, city, state, postcode, country, joined (days ago)
type Client = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    i32,
);

const CLIENTS: &[Client] = &[
    (
        "Sarah Mitchell",
        "Brightside Studio",
        "brightsidestudio",
        "Austin",
        "TX",
        "78701",
        "US",
        395,
    ),
    (
        "James Carter",
        "Carter & Co. Accounting",
        "carterandco",
        "Denver",
        "CO",
        "80202",
        "US",
        380,
    ),
    (
        "Emily Nguyen",
        "Lotus Wellness",
        "lotuswellness",
        "San Jose",
        "CA",
        "95113",
        "US",
        362,
    ),
    (
        "Michael Brooks",
        "Brooks Outdoor Supply",
        "brooksoutdoor",
        "Portland",
        "OR",
        "97205",
        "US",
        351,
    ),
    (
        "Olivia Bennett",
        "Bennett Photography",
        "bennettphoto",
        "Chicago",
        "IL",
        "60605",
        "US",
        340,
    ),
    (
        "Daniel Kim",
        "Seoul Kitchen",
        "seoulkitchenbbq",
        "Seattle",
        "WA",
        "98101",
        "US",
        322,
    ),
    (
        "Sophia Rossi",
        "Rossi Interiors",
        "rossiinteriors",
        "New York",
        "NY",
        "10013",
        "US",
        309,
    ),
    (
        "Liam O'Connor",
        "Harbor Craft Brewing",
        "harborcraft",
        "Boston",
        "MA",
        "02110",
        "US",
        296,
    ),
    (
        "Ava Thompson",
        "Thompson Law Group",
        "thompsonlaw",
        "Atlanta",
        "GA",
        "30303",
        "US",
        284,
    ),
    (
        "Noah Patel",
        "Patel Dental Care",
        "pateldental",
        "Houston",
        "TX",
        "77002",
        "US",
        270,
    ),
    (
        "Isabella Garcia",
        "Casa Verde Landscaping",
        "casaverde",
        "Phoenix",
        "AZ",
        "85004",
        "US",
        258,
    ),
    (
        "Ethan Walker",
        "Walker Fitness",
        "walkerfitness",
        "Nashville",
        "TN",
        "37203",
        "US",
        247,
    ),
    (
        "Mia Johnson",
        "Little Sprouts Daycare",
        "littlesprouts",
        "Columbus",
        "OH",
        "43215",
        "US",
        233,
    ),
    (
        "Lucas Schneider",
        "Schneider Engineering",
        "schneider-eng",
        "Munich",
        "BY",
        "80331",
        "DE",
        221,
    ),
    (
        "Charlotte Davies",
        "Davies & Hart Architects",
        "davieshart",
        "London",
        "",
        "EC1V 9HX",
        "GB",
        210,
    ),
    (
        "Benjamin Lee",
        "Pixelforge Games",
        "pixelforge",
        "Vancouver",
        "BC",
        "V6B 1A1",
        "CA",
        198,
    ),
    (
        "Amelia Wilson",
        "Wilson Realty",
        "wilsonrealty",
        "Miami",
        "FL",
        "33131",
        "US",
        186,
    ),
    (
        "Henry Adams",
        "Adams Auto Repair",
        "adamsauto",
        "Detroit",
        "MI",
        "48226",
        "US",
        175,
    ),
    (
        "Harper Clark",
        "Clark Marketing",
        "clarkmarketing",
        "Minneapolis",
        "MN",
        "55402",
        "US",
        163,
    ),
    (
        "Jack Robinson",
        "Robinson Coffee Roasters",
        "robinsoncoffee",
        "San Diego",
        "CA",
        "92101",
        "US",
        150,
    ),
    (
        "Grace Turner",
        "Turner Tutoring",
        "turnertutoring",
        "Raleigh",
        "NC",
        "27601",
        "US",
        138,
    ),
    (
        "Owen Murphy",
        "Murphy Plumbing",
        "murphyplumbing",
        "Philadelphia",
        "PA",
        "19103",
        "US",
        126,
    ),
    (
        "Chloe Martin",
        "Bloom Florist",
        "bloomflorist",
        "Sydney",
        "NSW",
        "2000",
        "AU",
        114,
    ),
    (
        "William Scott",
        "Scott Cloud Labs",
        "scottcloudlabs",
        "San Francisco",
        "CA",
        "94105",
        "US",
        101,
    ),
    (
        "Zoe Hall",
        "Hall Yoga Studio",
        "hallyoga",
        "Boulder",
        "CO",
        "80302",
        "US",
        90,
    ),
    (
        "Mason Young",
        "Young Electric",
        "youngelectric",
        "Dallas",
        "TX",
        "75201",
        "US",
        78,
    ),
    (
        "Lily Allen",
        "Petal & Pine Boutique",
        "petalandpine",
        "Charleston",
        "SC",
        "29401",
        "US",
        66,
    ),
    (
        "Elijah Wright",
        "Wright Logistics",
        "wrightlogistics",
        "Memphis",
        "TN",
        "38103",
        "US",
        55,
    ),
    (
        "Hannah King",
        "King's Bakery",
        "kingsbakery",
        "Toronto",
        "ON",
        "M5H 2N2",
        "CA",
        44,
    ),
    (
        "Leo Fischer",
        "Fischer Media",
        "fischermedia",
        "Berlin",
        "BE",
        "10117",
        "DE",
        33,
    ),
    (
        "Nora Evans",
        "Evans Veterinary Clinic",
        "evansvet",
        "Salt Lake City",
        "UT",
        "84101",
        "US",
        21,
    ),
    (
        "Samuel Green",
        "Greenline Solar",
        "greenlinesolar",
        "Sacramento",
        "CA",
        "95814",
        "US",
        12,
    ),
    (
        "Ella Baker",
        "Baker Event Co.",
        "bakerevents",
        "Las Vegas",
        "NV",
        "89101",
        "US",
        6,
    ),
    (
        "David Lopez",
        "Lopez Translations",
        "lopeztranslate",
        "Albuquerque",
        "NM",
        "87102",
        "US",
        3,
    ),
];

const GATEWAYS: &[&str] = &["stripe", "stripe", "stripe", "paypal", "manual"];
const TLDS: &[&str] = &[".com", ".com", ".com", ".net", ".io", ".org"];

struct Product {
    id: i64,
    name: String,
    group: String,
    requires_domain: bool,
    monthly: Option<(i64, i64)>,
    annually: Option<(i64, i64)>,
}

#[derive(Default)]
struct Line {
    description: String,
    amount: i64,
    kind: Option<&'static str>,
    related_id: Option<i64>,
}

struct Bill {
    user_id: i64,
    issued_ago: i32,
    lines: Vec<Line>,
    /// Days ago it was paid, and how.
    paid: Option<(i32, &'static str)>,
    order: Option<&'static str>,
    services: Vec<i64>,
    domains: Vec<i64>,
}

#[seeder(without_events)]
pub async fn demo() -> laravel::Result<()> {
    settings::put(&Settings {
        company_name: "CloudOnex".into(),
        company_email: "billing@cloudonex.com".into(),
        company_address: "548 Market Street, Suite 300\nSan Francisco, CA 94104\nUnited States".into(),
        currency: "USD".into(),
        currency_symbol: "$".into(),
        manual_enabled: true,
        manual_title: "Bank transfer".into(),
        manual_instructions:
            "Pay to CloudOnex Inc., account 000123456789, routing 121000358. Use your invoice number as the reference."
                .into(),
        affiliate_enabled: true,
        default_locale: "en".into(),
        admin_locale: "en".into(),
        locales: vec!["en".into()],
        language_switcher: false,
        detect_browser_language: false,
        ..Settings::default()
    })
    .await?;
    let mut branding = crate::support::branding::get().await?;
    branding.tagline = "Fast, friendly hosting for growing businesses".into();
    branding.announcement_text = "New: KVM VPS in Singapore. Save 20% with code WELCOME20".into();
    branding.announcement_url = "/vps-hosting".into();
    branding.socials.x = "https://x.com/cloudonex".into();
    branding.socials.linkedin = "https://www.linkedin.com/company/cloudonex".into();
    crate::support::branding::put(&branding).await?;

    let administrator = crate::support::permissions::administrator_role().await?;
    let admin = create!(User {
        name: "Alex Morgan",
        email: demo::ADMIN_EMAIL,
        password: demo::PASSWORD,
        role: "admin",
        staff_role_id: Some(administrator),
        email_verified_at: laravel::now(),
    })
    .await?;
    let admin_id = admin.id as i64;
    db::query!(
        "INSERT INTO users (name, email, password, role, staff_role_id, email_verified_at, created_at)
         SELECT 'Priya Shah', 'priya@cloudonex.com', password, 'admin',
            (SELECT id FROM roles WHERE name = 'Support'), now(), now() - interval '300 days'
         FROM users WHERE id = {admin_id}"
    )
    .insert()
    .await?;

    super::seed_catalog().await?;
    super::seed_content().await?;
    db::query!(
        "INSERT INTO servers (name, module, hostname, ip_address, max_accounts, nameservers, active) VALUES
            ('US East — Web 01', 'manual', 'web01.us-east.cloudonex.net', '203.0.113.10', 500, '[\"ns1.cloudonex.net\",\"ns2.cloudonex.net\"]', TRUE),
            ('US West — Web 02', 'manual', 'web02.us-west.cloudonex.net', '203.0.113.20', 500, '[\"ns1.cloudonex.net\",\"ns2.cloudonex.net\"]', TRUE),
            ('EU Central — VPS Node 1', 'manual', 'vps1.eu-central.cloudonex.net', '198.51.100.5', 120, '[]', TRUE)"
    )
    .insert()
    .await?;

    let clients = seed_clients(admin.id as i64).await?;
    seed_billing(&clients).await?;
    seed_support(&clients, admin.id as i64).await?;
    seed_quotes(&clients).await?;
    seed_affiliates(&clients).await?;
    seed_help(admin.id as i64).await?;
    seed_announcements().await?;

    Ok(())
}

async fn seed_clients(admin_id: i64) -> laravel::Result<Vec<i64>> {
    let demo_client = create!(User {
        name: CLIENTS[0].0,
        email: demo::CLIENT_EMAIL,
        password: demo::PASSWORD,
        company: Some(CLIENTS[0].1.to_owned()),
        email_verified_at: laravel::now(),
    })
    .await?;
    let mut ids = vec![demo_client.id as i64];

    for (index, &(name, company, stem, city, state, postcode, country, joined)) in CLIENTS.iter().enumerate() {
        let first = name.split(' ').next().unwrap_or(name).to_lowercase();
        let email = format!("{first}@{stem}.example");
        let phone = format!("+1 555 01{:02}", index);
        let address = format!("{} Main Street", 100 + index * 17);
        let id = if index == 0 {
            demo_client.id as i64
        } else {
            let id = db::query!(
                "INSERT INTO users (name, email, password, role, email_verified_at, created_at, updated_at)
                 SELECT {name}, {email}, password, 'client', now(), now(), now() FROM users WHERE id = {admin_id}
                 RETURNING id"
            )
            .insert_returning_id()
            .await?
            .expect("client id");
            ids.push(id);
            id
        };
        db::query!(
            "UPDATE users SET company = {company}, phone = {phone}, address1 = {address}, city = {city},
                state = {state}, postcode = {postcode}, country = {country},
                created_at = now() - make_interval(days => {joined}), updated_at = now() - make_interval(days => {joined})
             WHERE id = {id}"
        )
        .update()
        .await?;
    }

    Ok(ids)
}

async fn products() -> laravel::Result<Vec<Product>> {
    #[derive(laravel::db::FromRow)]
    struct Row {
        id: i64,
        name: String,
        slug: String,
        requires_domain: bool,
        monthly: Option<i64>,
        monthly_renew: Option<i64>,
        annually: Option<i64>,
        annually_renew: Option<i64>,
    }

    let rows = db::query!(
        "SELECT p.id, p.name, g.slug, p.requires_domain,
            (SELECT price FROM product_prices WHERE product_id = p.id AND cycle = 'monthly') AS monthly,
            (SELECT renew_price FROM product_prices WHERE product_id = p.id AND cycle = 'monthly') AS monthly_renew,
            (SELECT price FROM product_prices WHERE product_id = p.id AND cycle = 'annually') AS annually,
            (SELECT renew_price FROM product_prices WHERE product_id = p.id AND cycle = 'annually') AS annually_renew
         FROM products p JOIN product_groups g ON g.id = p.group_id
         WHERE p.kind IN ('shared', 'wordpress', 'vps') ORDER BY p.sort"
    )
    .select_as::<Row>()
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| Product {
            id: row.id,
            name: row.name,
            group: row.slug,
            requires_domain: row.requires_domain,
            monthly: row.monthly.zip(row.monthly_renew),
            annually: row.annually.zip(row.annually_renew),
        })
        .collect())
}

async fn seed_billing(clients: &[i64]) -> laravel::Result<()> {
    let catalog = products().await?;
    let mut dice = Dice(0x5eed_c10d_0e11);
    let mut servers = Vec::new();
    for hostname in [
        "web01.us-east.cloudonex.net",
        "web02.us-west.cloudonex.net",
        "vps1.eu-central.cloudonex.net",
    ] {
        let id: Option<i64> = db::query!("SELECT id FROM servers WHERE hostname = {hostname}")
            .scalar()
            .await?;
        servers.push(id.expect("demo server"));
    }
    let mut bills: Vec<Bill> = Vec::new();

    for (index, &user_id) in clients.iter().enumerate() {
        let (_, _, stem, .., joined) = CLIENTS[index];
        let count = if index == 0 { 3 } else { 1 + dice.below(3) };
        // The newest clients' first orders are still waiting for payment.
        let pending = joined < 8;
        // A few clients have stopped paying.
        let overdue = matches!(index, 7 | 18 | 26);

        for n in 0..count {
            // Some clients' services match what their tickets talk about.
            let product = match (index, n) {
                (0, _) => &catalog[[1, 4, 6][n as usize]],
                (6, 0) => &catalog[4],
                (15, 0) => &catalog[6],
                _ => dice.pick(&catalog),
            };
            let started = (joined - n * dice.below(60).max(1) - 1).max(1);
            // Overdue clients pay monthly, so they have a renewal to owe.
            let yearly =
                !(overdue && n == 0) && product.annually.is_some() && (product.monthly.is_none() || dice.chance(55));
            let (cycle, months, (price, renew)) = if yearly {
                ("annually", 12, product.annually.expect("annual price"))
            } else {
                ("monthly", 1, product.monthly.expect("monthly price"))
            };
            let tld = if n == 0 { ".com" } else { *dice.pick(TLDS) };
            let domain = product.requires_domain.then(|| {
                if n == 0 {
                    format!("{stem}{tld}")
                } else {
                    format!("{stem}-{}{tld}", ["shop", "blog", "app", "store"][n as usize % 4])
                }
            });
            let period = months * 30;
            let cycles_passed = started / period;
            let next_due = period - started % period;
            let status = if pending {
                "pending"
            } else if overdue && n == 0 {
                "suspended"
            } else if index == 21 && n == 0 {
                "cancelled"
            } else {
                "active"
            };
            let server = match product.group.as_str() {
                "vps-hosting" => servers[2],
                _ if index % 2 == 0 => servers[0],
                _ => servers[1],
            };
            let username = format!("{}{}", &stem[..stem.len().min(6)], n + 1).replace('-', "");
            let options = if product.group == "vps-hosting" {
                json!({ "Server location": "United States (Boston)", "Operating system": "Ubuntu 24.04" })
            } else {
                json!({})
            };
            let ip = (product.group == "vps-hosting").then(|| format!("198.51.100.{}", 20 + index));

            let service_id = db::query!(
                "INSERT INTO services (user_id, product_id, server_id, domain, status, billing_cycle, first_amount,
                    recurring_amount, options, registration_date, next_due_date, username, dedicated_ip, created_at,
                    updated_at)
                 VALUES ({user_id}, {product.id}, {server}, {domain}, {status}, {cycle}, {price}, {renew}, {options},
                    CURRENT_DATE - {started}, CURRENT_DATE + {next_due}, {username}, {ip},
                    now() - make_interval(days => {started}), now() - make_interval(days => {started}))
                 RETURNING id"
            )
            .insert_returning_id()
            .await?
            .expect("service id");

            let mut first = Bill {
                user_id,
                issued_ago: started,
                lines: vec![Line {
                    description: match &domain {
                        Some(domain) => format!("{} - {domain}", product.name),
                        None => product.name.clone(),
                    },
                    amount: price,
                    kind: Some("service"),
                    related_id: Some(service_id),
                }],
                paid: (!pending).then(|| (started - dice.below(2), *dice.pick(GATEWAYS))),
                order: Some(if pending { "pending" } else { "active" }),
                services: vec![service_id],
                domains: Vec::new(),
            };

            if let Some(name) = &domain
                && (n == 0 || dice.chance(50))
            {
                let tld = format!(".{}", name.split_once('.').map(|(_, tld)| tld).unwrap_or("com"));
                let register: Option<i64> = db::query!("SELECT register_price FROM tlds WHERE tld = {tld}")
                    .scalar()
                    .await?;
                let renew_domain: Option<i64> = db::query!("SELECT renew_price FROM tlds WHERE tld = {tld}")
                    .scalar()
                    .await?;
                let (register, renew_domain) = (register.unwrap_or(999), renew_domain.unwrap_or(1599));
                let years_passed = started / 365;
                let expires_in = 365 - started % 365;
                let transfer = n == 0 && index == 1;
                let domain_status = if pending || transfer { "pending" } else { "active" };
                let kind = if transfer { "transfer" } else { "register" };
                let domain_id = db::query!(
                    "INSERT INTO domains (user_id, service_id, name, tld, kind, status, years, billing_cycle,
                        first_amount, recurring_amount, registration_date, expiry_date, next_due_date, auto_renew,
                        privacy, nameservers, created_at, updated_at)
                     VALUES ({user_id}, {service_id}, {name}, {tld}, {kind}, {domain_status}, 1, 'annually',
                        {register}, {renew_domain}, CURRENT_DATE - {started}, CURRENT_DATE + {expires_in},
                        CURRENT_DATE + {expires_in}, TRUE, TRUE, '[\"ns1.cloudonex.net\",\"ns2.cloudonex.net\"]',
                        now() - make_interval(days => {started}), now() - make_interval(days => {started}))
                     RETURNING id"
                )
                .insert_returning_id()
                .await?
                .expect("domain id");
                first.lines.push(Line {
                    description: format!(
                        "Domain {}: {name} (1 year)",
                        if transfer { "transfer" } else { "registration" }
                    ),
                    amount: register,
                    kind: Some("domain"),
                    related_id: Some(domain_id),
                });
                first.domains.push(domain_id);

                for year in 1..=years_passed {
                    let issued = started - year * 365 + 14;
                    bills.push(Bill {
                        user_id,
                        issued_ago: issued,
                        lines: vec![Line {
                            description: format!("Domain renewal: {name} (1 year)"),
                            amount: renew_domain,
                            kind: Some("domain"),
                            related_id: Some(domain_id),
                        }],
                        paid: Some((issued - dice.below(5), *dice.pick(GATEWAYS))),
                        order: None,
                        services: Vec::new(),
                        domains: Vec::new(),
                    });
                }
            }
            bills.push(first);

            // Renewals since the first invoice; the latest is still open for some.
            for cycle_no in 1..=cycles_passed {
                let issued = started - cycle_no * period + 7;
                let latest = cycle_no == cycles_passed;
                let unpaid = latest && (status == "suspended" || (issued < 10 && dice.chance(60)));
                bills.push(Bill {
                    user_id,
                    issued_ago: issued.max(0),
                    lines: vec![Line {
                        description: match &domain {
                            Some(domain) => format!("{} - {domain} (renewal)", product.name),
                            None => format!("{} (renewal)", product.name),
                        },
                        amount: renew,
                        kind: Some("service"),
                        related_id: Some(service_id),
                    }],
                    paid: (!unpaid).then(|| ((issued - dice.below(6)).max(0), *dice.pick(GATEWAYS))),
                    order: None,
                    services: Vec::new(),
                    domains: Vec::new(),
                });
            }
        }
    }

    bills.sort_by_key(|bill| std::cmp::Reverse(bill.issued_ago));
    for bill in &bills {
        insert_bill(bill).await?;
    }

    // Overdue renewals suspend services after 14 days, so their invoices are older than that.
    db::query!(
        "UPDATE invoices SET issue_date = CURRENT_DATE - 24, due_date = CURRENT_DATE - 17
         WHERE status = 'unpaid' AND user_id IN (SELECT user_id FROM services WHERE status = 'suspended')"
    )
    .update()
    .await?;
    db::query!("UPDATE services SET suspend_reason = 'Overdue invoice' WHERE status = 'suspended'")
        .update()
        .await?;
    db::query!(
        "UPDATE services SET cancel_requested_at = now() - interval '9 days',
            cancel_reason = 'Moving the site to our new agency''s hosting.'
         WHERE status = 'cancelled'"
    )
    .update()
    .await?;

    // Account credit and an add-on licence for the demo client.
    let demo_client = clients[0];
    db::query!("UPDATE users SET credit = 2500 WHERE id = {demo_client}")
        .update()
        .await?;

    Ok(())
}

async fn insert_bill(bill: &Bill) -> laravel::Result<()> {
    let total: i64 = bill.lines.iter().map(|line| line.amount).sum();
    let status = if bill.paid.is_some() { "paid" } else { "unpaid" };
    let paid = bill.paid.is_some();
    let paid_ago = bill.paid.map(|(ago, _)| ago).unwrap_or(0);
    let amount_paid = if paid { total } else { 0 };
    let issued = bill.issued_ago;
    let hour = (issued * 7 % 9) + 9;
    let placeholder = numbers::placeholder();

    let invoice_id = db::query!(
        "INSERT INTO invoices (number, user_id, status, issue_date, due_date, paid_at, subtotal, total, amount_paid,
            currency, created_at, updated_at)
         VALUES ({placeholder}, {bill.user_id}, {status}, CURRENT_DATE - {issued}, CURRENT_DATE - {issued} + 7,
            CASE WHEN {paid} THEN now() - make_interval(days => {paid_ago}, hours => 2) END, {total}, {total},
            {amount_paid}, 'USD', now() - make_interval(days => {issued}) + make_interval(hours => {hour}),
            now() - make_interval(days => {paid_ago}))
         RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("invoice id");
    let number = numbers::assign("invoices", invoice_id, "INV-").await?;

    for (sort, line) in bill.lines.iter().enumerate() {
        let sort = sort as i32;
        db::query!(
            "INSERT INTO invoice_items (invoice_id, description, quantity, unit_amount, amount, related_kind,
                related_id, sort)
             VALUES ({invoice_id}, {line.description}, 1, {line.amount}, {line.amount}, {line.kind},
                {line.related_id}, {sort})"
        )
        .insert()
        .await?;
    }

    if let Some((paid_ago, gateway)) = bill.paid {
        let reference = match gateway {
            "stripe" => format!("pi_3Q{invoice_id:06}DemoCard"),
            "paypal" => format!("8XK{invoice_id:05}PP"),
            _ => format!("TRF-{invoice_id:05}"),
        };
        let fee = if gateway == "manual" { 0 } else { total * 29 / 1000 + 30 };
        db::query!(
            "INSERT INTO payments (invoice_id, user_id, gateway, reference, amount, fee, currency, created_at)
             VALUES ({invoice_id}, {bill.user_id}, {gateway}, {reference}, {total}, {fee}, 'USD',
                now() - make_interval(days => {paid_ago}, hours => 2))"
        )
        .insert()
        .await?;
        let message = format!("Invoice {number} paid");
        db::query!(
            "INSERT INTO activity_log (user_id, action, description, created_at)
             VALUES ({bill.user_id}, 'invoice.paid', {message}, now() - make_interval(days => {paid_ago}, hours => 2))"
        )
        .insert()
        .await?;
    }

    if let Some(order_status) = bill.order {
        let placeholder = numbers::placeholder();
        let method = bill.paid.map(|(_, gateway)| gateway).unwrap_or("manual");
        let order_id = db::query!(
            "INSERT INTO orders (number, user_id, status, subtotal, total, invoice_id, payment_method, ip_address,
                created_at, updated_at)
             VALUES ({placeholder}, {bill.user_id}, {order_status}, {total}, {total}, {invoice_id}, {method},
                '203.0.113.77', now() - make_interval(days => {issued}) + make_interval(hours => {hour}),
                now() - make_interval(days => {issued}))
             RETURNING id"
        )
        .insert_returning_id()
        .await?
        .expect("order id");
        let order_number = numbers::assign("orders", order_id, "ORD-").await?;
        for service_id in &bill.services {
            db::query!("UPDATE services SET order_id = {order_id} WHERE id = {service_id}")
                .update()
                .await?;
        }
        for domain_id in &bill.domains {
            db::query!("UPDATE domains SET order_id = {order_id} WHERE id = {domain_id}")
                .update()
                .await?;
        }
        let message = format!("Order {order_number} placed");
        db::query!(
            "INSERT INTO activity_log (user_id, action, description, created_at)
             VALUES ({bill.user_id}, 'order.placed', {message},
                now() - make_interval(days => {issued}) + make_interval(hours => {hour}))"
        )
        .insert()
        .await?;
    }

    Ok(())
}

/// subject, department, status, priority, client index, days ago, messages (staff?, body)
type Thread = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    usize,
    i32,
    &'static [(bool, &'static str)],
);

const TICKETS: &[Thread] = &[
    (
        "Website shows a 500 error after a plugin update",
        "Technical support",
        "open",
        "urgent",
        0,
        0,
        &[(
            false,
            "Hi team,\n\nAfter updating WooCommerce this morning, brightsidestudio.com shows **500 Internal Server Error** on every page. The admin dashboard won't load either.\n\nCould you take a look? We have a sale going live this afternoon.\n\nThanks,\nSarah",
        )],
    ),
    (
        "Can I upgrade from Premium to Business?",
        "Sales",
        "answered",
        "medium",
        0,
        3,
        &[
            (
                false,
                "We're adding an online store and expect more traffic. Can I upgrade my Premium plan to Business without moving the site?",
            ),
            (
                true,
                "Hi Sarah,\n\nAbsolutely: upgrades happen in place, with no downtime and no migration. You'll only pay the difference for the rest of your billing period.\n\nOpen **Services → Premium → Upgrade** in your client area, or reply here and I'll do it for you.\n\nPriya",
            ),
        ],
    ),
    (
        "Invoice shows the wrong company address",
        "Billing",
        "closed",
        "low",
        0,
        40,
        &[
            (
                false,
                "Our invoices still show our old office address. Can you update it to 220 Congress Ave?",
            ),
            (
                true,
                "Done! I've updated your billing address, and re-issued your last two invoices with the new one. You'll find them under **Invoices**.",
            ),
            (false, "Perfect, thank you!"),
        ],
    ),
    (
        "Emails going to spam",
        "Technical support",
        "customer_reply",
        "high",
        3,
        1,
        &[
            (
                false,
                "Order confirmation emails from our store are landing in customers' spam folders.",
            ),
            (
                true,
                "Thanks Michael. Your domain is missing SPF and DKIM records. I've added them in your DNS zone. It can take up to an hour to take effect; could you send a test order afterwards?",
            ),
            (
                false,
                "Sent a test just now and it still went to spam in Gmail. Anything else we can check?",
            ),
        ],
    ),
    (
        "Transfer of carterandco.com from another registrar",
        "Billing",
        "on_hold",
        "medium",
        1,
        6,
        &[
            (false, "I've ordered the transfer. Where do I find the EPP code?"),
            (
                true,
                "Your current registrar gives you the EPP (authorisation) code, usually under the domain's settings. Once you have it, paste it here and we'll start the transfer.",
            ),
        ],
    ),
    (
        "Need a staging copy of our WordPress site",
        "Technical support",
        "answered",
        "medium",
        6,
        2,
        &[
            (
                false,
                "Is there a way to test theme changes without touching the live site?",
            ),
            (
                true,
                "Yes! Your WordPress Business plan includes a staging tool. Go to **Services → WordPress Business → Staging** and click *Create staging site*. When you're happy, push the changes live in one click.",
            ),
        ],
    ),
    (
        "VPS running out of memory",
        "Technical support",
        "open",
        "high",
        15,
        0,
        &[(
            false,
            "Our game server on KVM 2 keeps getting killed by the OOM killer during peak hours. Can we add RAM temporarily, or should we move to KVM 4?",
        )],
    ),
    (
        "Refund for duplicate payment",
        "Billing",
        "closed",
        "medium",
        10,
        28,
        &[
            (false, "It looks like I was charged twice for invoice INV-01087."),
            (
                true,
                "You're right, sorry about that! I've refunded the duplicate charge. It should be back on your card in 5–10 business days.",
            ),
            (false, "Thanks for the quick fix."),
        ],
    ),
    (
        "Do you offer nonprofit discounts?",
        "Sales",
        "closed",
        "low",
        12,
        60,
        &[
            (
                false,
                "We're a small nonprofit daycare. Are there any discounts available?",
            ),
            (
                true,
                "We do! Registered nonprofits get 25% off any shared or WordPress plan. I've applied it to your account.",
            ),
        ],
    ),
    (
        "SSL certificate not working on www",
        "Technical support",
        "answered",
        "medium",
        19,
        4,
        &[
            (
                false,
                "https://robinsoncoffee.com works but https://www.robinsoncoffee.com shows a certificate warning.",
            ),
            (
                true,
                "The www record was pointing elsewhere. I've fixed the DNS and issued a certificate covering both names. Give it 10 minutes and try again.",
            ),
        ],
    ),
];

async fn seed_support(clients: &[i64], admin_id: i64) -> laravel::Result<()> {
    for &(subject, department, status, priority, client, days, messages) in TICKETS {
        let user_id = clients[client];
        let placeholder = numbers::placeholder();
        let replied = days * 24 - 2 + messages.len() as i32;
        let ticket_id = db::query!(
            "INSERT INTO tickets (number, user_id, department_id, subject, status, priority, assigned_to, service_id,
                last_reply_at, closed_at, rating, created_at, updated_at)
             VALUES ({placeholder}, {user_id}, (SELECT id FROM ticket_departments WHERE name = {department}),
                {subject}, {status}, {priority},
                CASE WHEN {status} = 'open' THEN NULL ELSE (SELECT id FROM users WHERE email = 'priya@cloudonex.com') END,
                (SELECT id FROM services WHERE user_id = {user_id} ORDER BY id LIMIT 1),
                now() - make_interval(hours => {replied}),
                CASE WHEN {status} = 'closed' THEN now() - make_interval(hours => {replied}) END,
                CASE WHEN {status} = 'closed' THEN 5 END,
                now() - make_interval(days => {days}, hours => 3), now() - make_interval(hours => {replied}))
             RETURNING id"
        )
        .insert_returning_id()
        .await?
        .expect("ticket id");
        numbers::assign("tickets", ticket_id, "TKT-").await?;

        for (index, &(staff, body)) in messages.iter().enumerate() {
            let hours = days * 24 + 3 - index as i32 * 2;
            db::query!(
                "INSERT INTO ticket_messages (ticket_id, author_id, author_name, staff, internal, body, created_at)
                 SELECT {ticket_id}, id, name, {staff}, FALSE, {body}, now() - make_interval(hours => {hours})
                 FROM users WHERE id = CASE WHEN {staff} THEN (SELECT id FROM users WHERE email = 'priya@cloudonex.com')
                    ELSE {user_id} END"
            )
            .insert()
            .await?;
        }
    }

    // A note only staff see, on the urgent ticket.
    db::query!(
        "INSERT INTO ticket_messages (ticket_id, author_id, author_name, staff, internal, body, created_at)
         SELECT t.id, u.id, u.name, TRUE, TRUE, 'Checked the error log: PHP memory limit hit after the update. Raising it to 512M.', now() - interval '20 minutes'
         FROM tickets t, users u WHERE t.priority = 'urgent' AND u.id = {admin_id}"
    )
    .insert()
    .await?;
    db::query!(
        "INSERT INTO canned_replies (title, body) VALUES
            ('Welcome', 'Thanks for reaching out! I''m looking into this now and will update you shortly.'),
            ('DNS propagation', 'DNS changes can take up to 24 hours to reach every network, though most see them within an hour.'),
            ('Closing check-in', 'I''m glad that''s sorted! I''ll close this ticket, but just reply if anything else comes up.')"
    )
    .insert()
    .await?;

    Ok(())
}

type QuoteSeed = (
    &'static str,
    Option<usize>,
    &'static str,
    i32,
    &'static [(&'static str, i64, i64)],
);

async fn seed_quotes(clients: &[i64]) -> laravel::Result<()> {
    // subject, client (None = a lead), status, days ago, items
    let quotes: &[QuoteSeed] = &[
        (
            "Website redesign and managed hosting",
            Some(0),
            "sent",
            2,
            &[
                ("Website redesign (10 pages)", 1, 249900),
                ("WordPress Business, 12 months", 1, 8388),
                ("Content migration", 1, 29900),
            ],
        ),
        (
            "Dedicated VPS cluster for game servers",
            Some(15),
            "accepted",
            12,
            &[
                ("KVM 4 VPS, 12 months", 3, 21588),
                ("Daily automatic backups, 12 months", 3, 3600),
                ("Load balancer setup", 1, 49900),
            ],
        ),
        (
            "Hosting for 12 franchise locations",
            None,
            "draft",
            0,
            &[
                ("Premium shared hosting, 12 months", 12, 4788),
                (".com domain registration", 12, 999),
            ],
        ),
        (
            "E-commerce migration from Shopify",
            Some(19),
            "declined",
            35,
            &[("Store migration", 1, 89900), ("Business hosting, 24 months", 1, 13176)],
        ),
    ];

    for &(subject, client, status, days, items) in quotes {
        let user_id = client.map(|index| clients[index]);
        let (lead_name, lead_email) = match client {
            None => (Some("Rachel Moore"), Some("rachel@sunrisefranchise.example")),
            Some(_) => (None, None),
        };
        let total: i64 = items.iter().map(|(_, qty, unit)| qty * unit).sum();
        let placeholder = numbers::placeholder();
        let notes = "Prices include setup and onboarding with our migration team.";
        let quote_id = db::query!(
            "INSERT INTO quotes (number, user_id, lead_name, lead_email, subject, status, valid_until, subtotal, total,
                notes, terms, created_at, updated_at)
             VALUES ({placeholder}, {user_id}, {lead_name}, {lead_email}, {subject}, {status}, CURRENT_DATE - {days} + 30,
                {total}, {total}, {notes}, 'Valid for 30 days. 50% due on acceptance.',
                now() - make_interval(days => {days}), now() - make_interval(days => {days}))
             RETURNING id"
        )
        .insert_returning_id()
        .await?
        .expect("quote id");
        numbers::assign("quotes", quote_id, "QUO-").await?;

        for (sort, &(description, quantity, unit)) in items.iter().enumerate() {
            let sort = sort as i32;
            let amount = quantity * unit;
            db::query!(
                "INSERT INTO quote_items (quote_id, description, quantity, unit_amount, amount, sort)
                 VALUES ({quote_id}, {description}, {quantity}, {unit}, {amount}, {sort})"
            )
            .insert()
            .await?;
        }
    }

    Ok(())
}

async fn seed_affiliates(clients: &[i64]) -> laravel::Result<()> {
    let demo_client = clients[0];
    let affiliate_id = db::query!(
        "INSERT INTO affiliates (user_id, code, visits, balance, withdrawn, active, created_at)
         VALUES ({demo_client}, 'BRIGHTSIDE', 412, 4185, 10000, TRUE, now() - interval '300 days') RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("affiliate id");

    for &(index, status) in &[
        (24usize, "approved"),
        (27, "approved"),
        (29, "approved"),
        (31, "pending"),
        (33, "pending"),
    ] {
        let referred = clients[index];
        db::query!(
            "INSERT INTO affiliate_referrals (affiliate_id, order_id, referred_user_id, amount, commission, status,
                created_at, updated_at)
             SELECT {affiliate_id}, o.id, {referred}, o.total, o.total / 10, {status}, o.created_at, o.created_at
             FROM orders o WHERE o.user_id = {referred} ORDER BY o.id LIMIT 1"
        )
        .insert()
        .await?;
        db::query!("UPDATE users SET referred_by = {affiliate_id} WHERE id = {referred}")
            .update()
            .await?;
    }
    db::query!(
        "INSERT INTO affiliate_payouts (affiliate_id, amount, method, reference, created_at) VALUES
            ({affiliate_id}, 5000, 'PayPal', 'PAYOUT-2291', now() - interval '120 days'),
            ({affiliate_id}, 5000, 'Account credit', NULL, now() - interval '45 days')"
    )
    .insert()
    .await?;

    Ok(())
}

type HelpArticle = (&'static str, &'static str, &'static str, bool);
type HelpCategory = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static [(&'static str, &'static [HelpArticle])],
);

async fn seed_help(admin_id: i64) -> laravel::Result<()> {
    // category (name, slug, icon, description), sections with (title, slug, body, promoted)
    let help: &[HelpCategory] = &[
        (
            "Getting started",
            "getting-started",
            "rocket",
            "Set up your account and launch your first website.",
            &[(
                "Your first steps",
                &[
                    (
                        "Point your domain to CloudOnex",
                        "point-your-domain",
                        "To use a domain registered elsewhere, change its nameservers to:\n\n- `ns1.cloudonex.net`\n- `ns2.cloudonex.net`\n\nChanges usually take effect within an hour, and always within 24 hours.\n\n## Keeping your current DNS\n\nIf you'd rather keep your DNS where it is, add an **A record** for your domain pointing to the IP address in your welcome email.",
                        true,
                    ),
                    (
                        "Install WordPress in one click",
                        "install-wordpress",
                        "Every shared and WordPress plan includes the one-click installer.\n\n1. Open **Services** and choose your plan.\n2. Click **Install WordPress**.\n3. Pick your domain, a site title and an admin password.\n\nYour site is ready in about a minute.",
                        true,
                    ),
                    (
                        "Upload your website files",
                        "upload-website-files",
                        "Use SFTP with the username and password from your welcome email. Upload files to the `public_html` folder.",
                        false,
                    ),
                ],
            )],
        ),
        (
            "Billing & payments",
            "billing",
            "card",
            "Invoices, payment methods, refunds and renewals.",
            &[(
                "Invoices and payments",
                &[
                    (
                        "Which payment methods do you accept?",
                        "payment-methods",
                        "We accept all major credit and debit cards, PayPal, and bank transfers. Card payments are processed securely by Stripe; we never store your card details.",
                        true,
                    ),
                    (
                        "How does the 30-day money-back guarantee work?",
                        "money-back-guarantee",
                        "If you're not happy within 30 days of your first order, open a ticket with the **Billing** team and we'll refund your hosting in full. Domain registrations can't be refunded.",
                        false,
                    ),
                    (
                        "Add funds to your account",
                        "add-funds",
                        "Prepay with **Add funds** in your client area. Credit is applied to new invoices automatically.",
                        false,
                    ),
                ],
            )],
        ),
        (
            "Domains",
            "domains",
            "globe",
            "Register, transfer and manage your domains.",
            &[(
                "Managing domains",
                &[
                    (
                        "Transfer a domain to CloudOnex",
                        "transfer-a-domain",
                        "1. Unlock the domain at your current registrar.\n2. Ask them for the EPP (authorisation) code.\n3. Order a transfer on our **Domains** page and enter the code.\n\nTransfers take 5–7 days and add a year to your registration.",
                        true,
                    ),
                    (
                        "What is WHOIS privacy?",
                        "whois-privacy",
                        "WHOIS privacy hides your name, address and phone number from public domain lookups. It's free with every domain we register.",
                        false,
                    ),
                ],
            )],
        ),
        (
            "Email",
            "email",
            "mail",
            "Set up mailboxes and fix delivery problems.",
            &[(
                "Email setup",
                &[
                    (
                        "Set up email on your phone",
                        "email-on-your-phone",
                        "Use these settings in your phone's mail app:\n\n| | Server | Port |\n|---|---|---|\n| Incoming (IMAP) | mail.yourdomain.com | 993 |\n| Outgoing (SMTP) | mail.yourdomain.com | 465 |\n\nYour username is your full email address.",
                        true,
                    ),
                    (
                        "Stop your emails going to spam",
                        "emails-going-to-spam",
                        "Make sure your domain has **SPF**, **DKIM** and **DMARC** records. Domains using our nameservers get SPF and DKIM automatically.",
                        false,
                    ),
                ],
            )],
        ),
    ];

    for (category_sort, &(name, slug, icon, description, sections)) in help.iter().enumerate() {
        let category_sort = category_sort as i32;
        let category_id = db::query!(
            "INSERT INTO help_categories (slug, name, description, icon, sort) VALUES ({slug}, {name}, {description}, {icon}, {category_sort}) RETURNING id"
        )
        .insert_returning_id()
        .await?
        .expect("category id");

        for (section_sort, &(section, articles)) in sections.iter().enumerate() {
            let section_sort = section_sort as i32;
            let section_id = db::query!(
                "INSERT INTO help_sections (category_id, name, sort) VALUES ({category_id}, {section}, {section_sort}) RETURNING id"
            )
            .insert_returning_id()
            .await?
            .expect("section id");

            for (sort, &(title, article_slug, body, promoted)) in articles.iter().enumerate() {
                let sort = sort as i32;
                let views = 40 + (title.len() as i32 * 13) % 900;
                let helpful = views / 9;
                let not_helpful = views / 70;
                db::query!(
                    "INSERT INTO help_articles (slug, section_id, title, body, published, promoted, sort, views, helpful,
                        not_helpful, author_id, published_at)
                     VALUES ({article_slug}, {section_id}, {title}, {body}, TRUE, {promoted}, {sort}, {views}, {helpful},
                        {not_helpful}, {admin_id}, now() - interval '200 days')"
                )
                .insert()
                .await?;
            }
        }
    }

    Ok(())
}

async fn seed_announcements() -> laravel::Result<()> {
    db::query!(
        "INSERT INTO announcements (slug, title, body, published, published_at, created_at) VALUES
            ('free-cdn-for-business-plans', 'Free CDN on every Business plan',
             'Business and WordPress Business plans now include our global CDN at no extra cost. It''s switched on automatically: your visitors get pages from the location nearest to them.',
             TRUE, now() - interval '18 days', now() - interval '18 days'),
            ('php-8-4-available', 'PHP 8.4 is now available',
             'You can switch any site to PHP 8.4 under **Services → PHP version**. PHP 8.1 reaches end of life soon; we''ll email you before moving remaining sites.',
             TRUE, now() - interval '47 days', now() - interval '47 days')"
    )
    .insert()
    .await?;

    Ok(())
}
