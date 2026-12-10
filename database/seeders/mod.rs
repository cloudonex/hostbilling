mod demo;

pub use demo::demo;
use laravel::db::{self, seeder};
use laravel::model::create;
use serde_json::json;

use crate::models::User;
use crate::support::settings::{self, Settings};

struct Plan {
    group: &'static str,
    kind: &'static str,
    name: &'static str,
    slug: &'static str,
    tagline: &'static str,
    badge: Option<&'static str>,
    features: &'static [&'static str],
    free_domain: bool,
    requires_domain: bool,
    /// Monthly list price, then the monthly intro price per cycle (monthly, annually, biennially, quadrennially).
    list: i64,
    intro: [i64; 4],
    renew: i64,
}

const PLANS: &[Plan] = &[
    Plan {
        group: "shared-hosting",
        kind: "shared",
        name: "Starter",
        slug: "starter",
        tagline: "Everything you need to launch one website.",
        badge: None,
        features: &[
            "1 website",
            "25 GB NVMe storage",
            "Free SSL certificates",
            "Weekly backups",
            "1 email account",
            "Unmetered bandwidth",
        ],
        free_domain: false,
        requires_domain: true,
        list: 799,
        intro: [799, 299, 269, 249],
        renew: 599,
    },
    Plan {
        group: "shared-hosting",
        kind: "shared",
        name: "Premium",
        slug: "premium",
        tagline: "More power and a free domain for growing sites.",
        badge: Some("Most popular"),
        features: &[
            "100 websites",
            "100 GB NVMe storage",
            "Free domain for 1 year",
            "Free SSL certificates",
            "Daily backups",
            "Free email accounts",
        ],
        free_domain: true,
        requires_domain: true,
        list: 1199,
        intro: [1199, 399, 349, 299],
        renew: 899,
    },
    Plan {
        group: "shared-hosting",
        kind: "shared",
        name: "Business",
        slug: "business",
        tagline: "Speed and resources for online stores.",
        badge: Some("Best value"),
        features: &[
            "100 websites",
            "200 GB NVMe storage",
            "Free domain for 1 year",
            "Daily and on-demand backups",
            "Free CDN",
            "Priority support",
        ],
        free_domain: true,
        requires_domain: true,
        list: 1699,
        intro: [1699, 549, 479, 399],
        renew: 1299,
    },
    Plan {
        group: "wordpress-hosting",
        kind: "wordpress",
        name: "WordPress Starter",
        slug: "wordpress-starter",
        tagline: "Managed WordPress with automatic updates.",
        badge: None,
        features: &[
            "1 WordPress site",
            "50 GB NVMe storage",
            "Managed updates",
            "WordPress acceleration",
            "Free SSL",
            "Malware scanner",
        ],
        free_domain: true,
        requires_domain: true,
        list: 999,
        intro: [999, 399, 349, 299],
        renew: 799,
    },
    Plan {
        group: "wordpress-hosting",
        kind: "wordpress",
        name: "WordPress Business",
        slug: "wordpress-business",
        tagline: "Staging, CDN and WooCommerce optimisation.",
        badge: Some("Most popular"),
        features: &[
            "50 WordPress sites",
            "200 GB NVMe storage",
            "Staging tool",
            "WooCommerce optimisation",
            "Free CDN",
            "Daily backups",
        ],
        free_domain: true,
        requires_domain: true,
        list: 1999,
        intro: [1999, 699, 599, 499],
        renew: 1499,
    },
    Plan {
        group: "vps-hosting",
        kind: "vps",
        name: "KVM 1",
        slug: "kvm-1",
        tagline: "A capable VPS for small projects.",
        badge: None,
        features: &[
            "1 vCPU core",
            "4 GB RAM",
            "50 GB NVMe disk",
            "4 TB bandwidth",
            "Full root access",
            "Dedicated IPv4",
        ],
        free_domain: false,
        requires_domain: false,
        list: 1199,
        intro: [1199, 699, 599, 499],
        renew: 999,
    },
    Plan {
        group: "vps-hosting",
        kind: "vps",
        name: "KVM 2",
        slug: "kvm-2",
        tagline: "The sweet spot for apps and stores.",
        badge: Some("Most popular"),
        features: &[
            "2 vCPU cores",
            "8 GB RAM",
            "100 GB NVMe disk",
            "8 TB bandwidth",
            "Full root access",
            "Weekly snapshots",
        ],
        free_domain: false,
        requires_domain: false,
        list: 1999,
        intro: [1999, 999, 899, 799],
        renew: 1599,
    },
    Plan {
        group: "vps-hosting",
        kind: "vps",
        name: "KVM 4",
        slug: "kvm-4",
        tagline: "Serious resources for busy workloads.",
        badge: None,
        features: &[
            "4 vCPU cores",
            "16 GB RAM",
            "200 GB NVMe disk",
            "16 TB bandwidth",
            "Full root access",
            "Daily snapshots",
        ],
        free_domain: false,
        requires_domain: false,
        list: 3499,
        intro: [3499, 1799, 1599, 1399],
        renew: 2999,
    },
];

const CYCLES: [(&str, i64); 4] = [
    ("monthly", 1),
    ("annually", 12),
    ("biennially", 24),
    ("quadrennially", 48),
];

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    settings::put(&Settings::default()).await?;

    create!(User {
        name: "Site Administrator",
        email: "admin@example.com",
        password: "password",
        role: "admin",
        staff_role_id: Some(crate::support::permissions::administrator_role().await?),
        email_verified_at: laravel::now(),
    })
    .await?;
    create!(User {
        name: "Demo Client",
        email: "client@example.com",
        password: "password",
        company: Some("Demo Studio LLC".to_owned()),
        country: Some("US".to_owned()),
        email_verified_at: laravel::now(),
    })
    .await?;

    seed_catalog().await?;
    seed_content().await?;

    Ok(())
}

/// Non-hosting examples: a one-time service, a licence sold in seats, and a recurring care plan.
async fn seed_general_products() -> laravel::Result<()> {
    let group_id = db::query!(
        "INSERT INTO product_groups (name, slug, headline, sort, storefront)
         VALUES ('Services & Apps', 'services', 'Expert help and software for your website', 4, 'store') RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("group id");

    let design_fields = json!([
        { "key": "business-name", "label": "Business name", "kind": "text", "required": true, "choices": [] },
        { "key": "current-website", "label": "Current website", "kind": "url", "required": false,
          "hint": "Leave blank if you don't have one yet.", "choices": [] },
        { "key": "project-brief", "label": "Project brief", "kind": "textarea", "required": true,
          "hint": "Pages you need, colours you like, sites you admire.", "choices": [] },
    ]);
    let license_fields = json!([
        { "key": "licensed-domain", "label": "Domain to license", "kind": "text", "required": true, "choices": [] },
    ]);

    let products = [
        (
            "service",
            "Website Design",
            "website-design",
            "A custom five-page website, designed and built by our team.",
            json!([
                "Custom design for your brand",
                "Up to 5 pages",
                "Mobile-friendly",
                "Two rounds of revisions",
                "Delivered in 14 days"
            ]),
            Some("Popular"),
            "manual",
            None::<&str>,
            false,
            None::<i32>,
            design_fields,
            vec![("onetime", 49900, 0, 0, Some(69900))],
        ),
        (
            "license",
            "SiteShield Security",
            "siteshield",
            "Malware scanning and firewall plugin licence for WordPress.",
            json!([
                "Daily malware scans",
                "Web application firewall",
                "Login protection",
                "Priority updates"
            ]),
            None,
            "license",
            Some("Install the plugin, then paste your licence key under Settings → SiteShield."),
            true,
            Some(25),
            license_fields,
            vec![("annually", 4900, 4900, 0, None), ("onetime", 14900, 0, 0, None)],
        ),
        (
            "service",
            "WordPress Care Plan",
            "wordpress-care",
            "We keep WordPress, themes and plugins updated and backed up every month.",
            json!([
                "Weekly updates",
                "Uptime monitoring",
                "Monthly report",
                "30 minutes of edits each month"
            ]),
            None,
            "instant",
            Some("Reply to your welcome email with your WordPress admin login and we'll take it from there."),
            false,
            None,
            json!([]),
            vec![
                ("monthly", 2900, 2900, 4900, None),
                ("annually", 29000, 29000, 0, Some(34800)),
            ],
        ),
    ];

    for (
        sort,
        (kind, name, slug, tagline, features, badge, delivery, note, allow_quantity, max_quantity, fields, prices),
    ) in products.into_iter().enumerate()
    {
        let sort = sort as i32;
        let id = db::query!(
            "INSERT INTO products (group_id, kind, name, slug, tagline, features, badge, requires_domain, sort, delivery,
                delivery_note, allow_quantity, max_quantity, custom_fields)
             VALUES ({group_id}, {kind}, {name}, {slug}, {tagline}, {features}, {badge}, FALSE, {sort}, {delivery},
                {note}, {allow_quantity}, {max_quantity}, {fields}) RETURNING id"
        )
        .insert_returning_id()
        .await?
        .expect("product id");

        for (cycle, price, renew, setup, list) in prices {
            db::query!(
                "INSERT INTO product_prices (product_id, cycle, price, renew_price, setup_fee, list_price)
                 VALUES ({id}, {cycle}, {price}, {renew}, {setup}, {list})"
            )
            .insert()
            .await?;
        }

        if delivery == "license" {
            let keys = (1..=10)
                .map(|n| format!("SHLD-DEMO-{n:04}-KEY"))
                .collect::<Vec<_>>()
                .join("\n");
            crate::actions::licenses::add(id, &keys).await?;
        }
    }

    Ok(())
}

async fn seed_catalog() -> laravel::Result<()> {
    let groups = [
        (
            "Shared Hosting",
            "shared-hosting",
            "Fast, secure web hosting for every website",
            1,
        ),
        (
            "WordPress Hosting",
            "wordpress-hosting",
            "Managed WordPress, tuned for speed",
            2,
        ),
        (
            "VPS Hosting",
            "vps-hosting",
            "KVM virtual servers with full root access",
            3,
        ),
    ];

    for (name, slug, headline, sort) in groups {
        db::query!(
            "INSERT INTO product_groups (name, slug, headline, sort) VALUES ({name}, {slug}, {headline}, {sort})"
        )
        .insert()
        .await?;
    }

    for (sort, plan) in PLANS.iter().enumerate() {
        let sort = sort as i32;
        let features = json!(plan.features);
        let welcome =
            "Your control panel login and nameservers are below. Point your domain to these nameservers to go live.";

        let id = db::query!(
            "INSERT INTO products (group_id, kind, name, slug, tagline, features, badge, free_domain, requires_domain, sort, welcome_email)
             VALUES ((SELECT id FROM product_groups WHERE slug = {plan.group}), {plan.kind}, {plan.name}, {plan.slug},
                {plan.tagline}, {features}, {plan.badge}, {plan.free_domain}, {plan.requires_domain}, {sort}, {welcome})
             RETURNING id"
        )
        .insert_returning_id()
        .await?
        .expect("product id");

        for (&(cycle, months), intro) in CYCLES.iter().zip(plan.intro) {
            let price = intro * months;
            let renew = if months == 1 { plan.list } else { plan.renew * months };
            let list = plan.list * months;

            db::query!(
                "INSERT INTO product_prices (product_id, cycle, price, renew_price, setup_fee, list_price)
                 VALUES ({id}, {cycle}, {price}, {renew}, 0, {list})"
            )
            .insert()
            .await?;
        }

        if plan.kind == "vps" {
            let os = json!([
                { "label": "Ubuntu 24.04", "value": "ubuntu-24.04", "monthly": 0 },
                { "label": "Debian 12", "value": "debian-12", "monthly": 0 },
                { "label": "AlmaLinux 9", "value": "almalinux-9", "monthly": 0 },
                { "label": "Ubuntu 24.04 with cPanel", "value": "ubuntu-cpanel", "monthly": 1599 },
            ]);
            let location = json!([
                { "label": "United States (Boston)", "value": "us-bos", "monthly": 0 },
                { "label": "Germany (Frankfurt)", "value": "de-fra", "monthly": 0 },
                { "label": "Singapore", "value": "sg-sin", "monthly": 0 },
            ]);
            let backups = json!([{ "label": "Daily automatic backups", "value": "yes", "monthly": 300 }]);

            db::query!(
                "INSERT INTO product_options (product_id, name, kind, choices, sort) VALUES
                    ({id}, 'Server location', 'select', {location}, 1),
                    ({id}, 'Operating system', 'select', {os}, 2),
                    ({id}, 'Backups', 'checkbox', {backups}, 3)"
            )
            .insert()
            .await?;
        }
    }

    seed_general_products().await?;

    let tlds = [
        (".com", 999, 1199, 1599, true, 1),
        (".net", 1199, 1299, 1699, true, 2),
        (".org", 899, 1099, 1499, true, 3),
        (".io", 3499, 3999, 4999, true, 4),
        (".co", 1499, 1999, 2999, true, 5),
        (".online", 99, 2999, 3499, true, 6),
        (".store", 199, 3999, 4999, false, 7),
        (".dev", 1299, 1399, 1699, false, 8),
        (".app", 1299, 1499, 1799, false, 9),
        (".xyz", 199, 1299, 1499, false, 10),
    ];

    for (tld, register, transfer, renew, featured, sort) in tlds {
        db::query!(
            "INSERT INTO tlds (tld, register_price, transfer_price, renew_price, featured, sort)
             VALUES ({tld}, {register}, {transfer}, {renew}, {featured}, {sort})"
        )
        .insert()
        .await?;
    }

    db::query!("INSERT INTO coupons (code, kind, value, recurring) VALUES ('WELCOME20', 'percent', 2000, FALSE)")
        .insert()
        .await?;

    Ok(())
}

async fn seed_content() -> laravel::Result<()> {
    let pages = [
        (
            "about",
            "About us",
            "<h2>Fast, reliable hosting with real people behind it</h2><p>We're an independent hosting company focused on fast, reliable infrastructure and friendly support.</p><p>Our servers run on NVMe storage in Tier III data centres, and every plan includes free SSL and daily monitoring.</p>",
        ),
        (
            "terms",
            "Terms of service",
            "<p>By ordering a service you agree to these terms.</p><ol><li><p>Services renew automatically until cancelled.</p></li><li><p>Invoices are due on the date shown.</p></li><li><p>Overdue services may be suspended.</p></li><li><p>Abuse, spam and illegal content are not allowed.</p></li></ol>",
        ),
        (
            "privacy",
            "Privacy policy",
            "<p>We collect only the information needed to provide and bill for your services. We never sell your data.</p><p>Payment details are handled by our payment providers and never stored on our servers.</p>",
        ),
    ];

    let home = crate::support::blocks::default_home();
    db::query!(
        "INSERT INTO pages (slug, title, seo_title, blocks, is_home, show_in_footer, sort)
         VALUES ('home', 'Home', 'Web hosting, VPS and domains', {home}, TRUE, FALSE, 0)"
    )
    .insert()
    .await?;

    for (sort, (slug, title, html)) in pages.into_iter().enumerate() {
        let sort = sort as i32 + 1;
        let blocks = serde_json::json!([{ "id": format!("{slug}-text"), "type": "rich_text", "data": { "html": html, "width": "narrow" } }]);

        db::query!("INSERT INTO pages (slug, title, blocks, sort) VALUES ({slug}, {title}, {blocks}, {sort})")
            .insert()
            .await?;
    }

    db::query!(
        "INSERT INTO announcements (slug, title, body) VALUES
            ('new-singapore-region', 'New Singapore VPS region', '<p>KVM VPS plans can now be deployed in Singapore, with low latency across Southeast Asia.</p>')"
    )
    .insert()
    .await?;

    Ok(())
}
