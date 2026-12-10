use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        r#"
ALTER TABLE users
    ADD COLUMN role VARCHAR(20) NOT NULL DEFAULT 'client',
    ADD COLUMN status VARCHAR(20) NOT NULL DEFAULT 'active',
    ADD COLUMN company VARCHAR(255),
    ADD COLUMN phone VARCHAR(50),
    ADD COLUMN address1 VARCHAR(255),
    ADD COLUMN address2 VARCHAR(255),
    ADD COLUMN city VARCHAR(120),
    ADD COLUMN state VARCHAR(120),
    ADD COLUMN postcode VARCHAR(30),
    ADD COLUMN country CHAR(2),
    ADD COLUMN credit BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN referred_by BIGINT,
    ADD COLUMN admin_notes TEXT;

CREATE TABLE settings (
    key VARCHAR(100) PRIMARY KEY,
    value JSONB NOT NULL
);

CREATE TABLE product_groups (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(255) NOT NULL UNIQUE,
    headline VARCHAR(255),
    description TEXT,
    sort INTEGER NOT NULL DEFAULT 0,
    hidden BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE servers (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    module VARCHAR(40) NOT NULL DEFAULT 'manual',
    hostname VARCHAR(255) NOT NULL,
    ip_address VARCHAR(64),
    username VARCHAR(255),
    secret TEXT,
    port INTEGER,
    secure BOOLEAN NOT NULL DEFAULT TRUE,
    max_accounts INTEGER,
    nameservers JSONB NOT NULL DEFAULT '[]',
    active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE products (
    id BIGSERIAL PRIMARY KEY,
    group_id BIGINT NOT NULL REFERENCES product_groups(id) ON DELETE RESTRICT,
    kind VARCHAR(20) NOT NULL DEFAULT 'shared',
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(255) NOT NULL UNIQUE,
    tagline VARCHAR(255),
    description TEXT,
    features JSONB NOT NULL DEFAULT '[]',
    badge VARCHAR(60),
    module VARCHAR(40) NOT NULL DEFAULT 'manual',
    module_config JSONB NOT NULL DEFAULT '{{}}',
    server_id BIGINT REFERENCES servers(id) ON DELETE SET NULL,
    auto_setup BOOLEAN NOT NULL DEFAULT FALSE,
    requires_domain BOOLEAN NOT NULL DEFAULT TRUE,
    free_domain BOOLEAN NOT NULL DEFAULT FALSE,
    stock INTEGER,
    hidden BOOLEAN NOT NULL DEFAULT FALSE,
    sort INTEGER NOT NULL DEFAULT 0,
    welcome_email TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE product_prices (
    id BIGSERIAL PRIMARY KEY,
    product_id BIGINT NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    cycle VARCHAR(20) NOT NULL,
    price BIGINT NOT NULL,
    renew_price BIGINT NOT NULL,
    setup_fee BIGINT NOT NULL DEFAULT 0,
    list_price BIGINT,
    UNIQUE (product_id, cycle)
);

CREATE TABLE product_options (
    id BIGSERIAL PRIMARY KEY,
    product_id BIGINT NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    kind VARCHAR(20) NOT NULL DEFAULT 'select',
    choices JSONB NOT NULL DEFAULT '[]',
    required BOOLEAN NOT NULL DEFAULT TRUE,
    sort INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE tlds (
    id BIGSERIAL PRIMARY KEY,
    tld VARCHAR(63) NOT NULL UNIQUE,
    register_price BIGINT NOT NULL,
    transfer_price BIGINT NOT NULL,
    renew_price BIGINT NOT NULL,
    registrar VARCHAR(40) NOT NULL DEFAULT 'manual',
    epp_required BOOLEAN NOT NULL DEFAULT TRUE,
    featured BOOLEAN NOT NULL DEFAULT FALSE,
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    sort INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE coupons (
    id BIGSERIAL PRIMARY KEY,
    code VARCHAR(60) NOT NULL UNIQUE,
    kind VARCHAR(20) NOT NULL DEFAULT 'percent',
    value BIGINT NOT NULL,
    product_ids JSONB NOT NULL DEFAULT '[]',
    cycles JSONB NOT NULL DEFAULT '[]',
    recurring BOOLEAN NOT NULL DEFAULT FALSE,
    new_clients_only BOOLEAN NOT NULL DEFAULT FALSE,
    max_uses INTEGER,
    uses INTEGER NOT NULL DEFAULT 0,
    starts_at DATE,
    expires_at DATE,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE carts (
    id UUID PRIMARY KEY,
    user_id BIGINT REFERENCES users(id) ON DELETE SET NULL,
    items JSONB NOT NULL DEFAULT '[]',
    coupon_code VARCHAR(60),
    affiliate_id BIGINT,
    completed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE affiliates (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    code VARCHAR(40) NOT NULL UNIQUE,
    commission_kind VARCHAR(20),
    commission_value BIGINT,
    visits INTEGER NOT NULL DEFAULT 0,
    balance BIGINT NOT NULL DEFAULT 0,
    withdrawn BIGINT NOT NULL DEFAULT 0,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE invoices (
    id BIGSERIAL PRIMARY KEY,
    number VARCHAR(40) NOT NULL UNIQUE,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    status VARCHAR(20) NOT NULL DEFAULT 'unpaid',
    issue_date DATE NOT NULL,
    due_date DATE NOT NULL,
    paid_at TIMESTAMPTZ,
    subtotal BIGINT NOT NULL DEFAULT 0,
    discount BIGINT NOT NULL DEFAULT 0,
    tax_rate INTEGER NOT NULL DEFAULT 0,
    tax BIGINT NOT NULL DEFAULT 0,
    total BIGINT NOT NULL DEFAULT 0,
    amount_paid BIGINT NOT NULL DEFAULT 0,
    currency CHAR(3) NOT NULL DEFAULT 'USD',
    notes TEXT,
    reminded_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX invoices_user_status_index ON invoices (user_id, status);

CREATE TABLE orders (
    id BIGSERIAL PRIMARY KEY,
    number VARCHAR(40) NOT NULL UNIQUE,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    status VARCHAR(20) NOT NULL DEFAULT 'pending',
    coupon_code VARCHAR(60),
    subtotal BIGINT NOT NULL DEFAULT 0,
    discount BIGINT NOT NULL DEFAULT 0,
    tax BIGINT NOT NULL DEFAULT 0,
    total BIGINT NOT NULL DEFAULT 0,
    invoice_id BIGINT REFERENCES invoices(id) ON DELETE SET NULL,
    affiliate_id BIGINT REFERENCES affiliates(id) ON DELETE SET NULL,
    payment_method VARCHAR(30),
    ip_address VARCHAR(64),
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE services (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    order_id BIGINT REFERENCES orders(id) ON DELETE SET NULL,
    product_id BIGINT NOT NULL REFERENCES products(id) ON DELETE RESTRICT,
    server_id BIGINT REFERENCES servers(id) ON DELETE SET NULL,
    domain VARCHAR(255),
    status VARCHAR(20) NOT NULL DEFAULT 'pending',
    billing_cycle VARCHAR(20) NOT NULL,
    first_amount BIGINT NOT NULL DEFAULT 0,
    recurring_amount BIGINT NOT NULL DEFAULT 0,
    options JSONB NOT NULL DEFAULT '[]',
    registration_date DATE,
    next_due_date DATE,
    username VARCHAR(255),
    password TEXT,
    dedicated_ip VARCHAR(64),
    access_details TEXT,
    module_data JSONB NOT NULL DEFAULT '{{}}',
    suspend_reason VARCHAR(255),
    cancel_requested_at TIMESTAMPTZ,
    cancel_reason TEXT,
    admin_notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX services_user_index ON services (user_id, status);
CREATE INDEX services_due_index ON services (status, next_due_date);

CREATE TABLE domains (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    order_id BIGINT REFERENCES orders(id) ON DELETE SET NULL,
    service_id BIGINT REFERENCES services(id) ON DELETE SET NULL,
    name VARCHAR(255) NOT NULL,
    tld VARCHAR(63) NOT NULL,
    kind VARCHAR(20) NOT NULL DEFAULT 'register',
    registrar VARCHAR(40) NOT NULL DEFAULT 'manual',
    status VARCHAR(20) NOT NULL DEFAULT 'pending',
    years INTEGER NOT NULL DEFAULT 1,
    billing_cycle VARCHAR(20) NOT NULL DEFAULT 'annually',
    first_amount BIGINT NOT NULL DEFAULT 0,
    recurring_amount BIGINT NOT NULL DEFAULT 0,
    registration_date DATE,
    expiry_date DATE,
    next_due_date DATE,
    auto_renew BOOLEAN NOT NULL DEFAULT TRUE,
    privacy BOOLEAN NOT NULL DEFAULT FALSE,
    nameservers JSONB NOT NULL DEFAULT '[]',
    epp_code TEXT,
    admin_notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX domains_user_index ON domains (user_id, status);
CREATE INDEX domains_due_index ON domains (status, next_due_date);

CREATE TABLE invoice_items (
    id BIGSERIAL PRIMARY KEY,
    invoice_id BIGINT NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
    description TEXT NOT NULL,
    quantity INTEGER NOT NULL DEFAULT 1,
    unit_amount BIGINT NOT NULL,
    amount BIGINT NOT NULL,
    related_kind VARCHAR(20) NOT NULL DEFAULT 'manual',
    related_id BIGINT,
    period_start DATE,
    period_end DATE,
    taxed BOOLEAN NOT NULL DEFAULT TRUE,
    sort INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX invoice_items_related_index ON invoice_items (related_kind, related_id);

CREATE TABLE payments (
    id BIGSERIAL PRIMARY KEY,
    invoice_id BIGINT REFERENCES invoices(id) ON DELETE SET NULL,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    gateway VARCHAR(30) NOT NULL,
    reference VARCHAR(255),
    amount BIGINT NOT NULL,
    fee BIGINT NOT NULL DEFAULT 0,
    currency CHAR(3) NOT NULL DEFAULT 'USD',
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX payments_gateway_reference_unique ON payments (gateway, reference) WHERE reference IS NOT NULL;

CREATE TABLE quotes (
    id BIGSERIAL PRIMARY KEY,
    number VARCHAR(40) NOT NULL UNIQUE,
    user_id BIGINT REFERENCES users(id) ON DELETE SET NULL,
    lead_name VARCHAR(255),
    lead_email VARCHAR(255),
    subject VARCHAR(255) NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'draft',
    valid_until DATE NOT NULL,
    subtotal BIGINT NOT NULL DEFAULT 0,
    discount BIGINT NOT NULL DEFAULT 0,
    tax_rate INTEGER NOT NULL DEFAULT 0,
    tax BIGINT NOT NULL DEFAULT 0,
    total BIGINT NOT NULL DEFAULT 0,
    notes TEXT,
    terms TEXT,
    invoice_id BIGINT REFERENCES invoices(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE quote_items (
    id BIGSERIAL PRIMARY KEY,
    quote_id BIGINT NOT NULL REFERENCES quotes(id) ON DELETE CASCADE,
    description TEXT NOT NULL,
    quantity INTEGER NOT NULL DEFAULT 1,
    unit_amount BIGINT NOT NULL,
    amount BIGINT NOT NULL,
    sort INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE affiliate_referrals (
    id BIGSERIAL PRIMARY KEY,
    affiliate_id BIGINT NOT NULL REFERENCES affiliates(id) ON DELETE CASCADE,
    order_id BIGINT REFERENCES orders(id) ON DELETE SET NULL,
    referred_user_id BIGINT REFERENCES users(id) ON DELETE SET NULL,
    amount BIGINT NOT NULL DEFAULT 0,
    commission BIGINT NOT NULL DEFAULT 0,
    status VARCHAR(20) NOT NULL DEFAULT 'pending',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE affiliate_payouts (
    id BIGSERIAL PRIMARY KEY,
    affiliate_id BIGINT NOT NULL REFERENCES affiliates(id) ON DELETE CASCADE,
    amount BIGINT NOT NULL,
    method VARCHAR(40) NOT NULL DEFAULT 'credit',
    reference VARCHAR(255),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE pages (
    id BIGSERIAL PRIMARY KEY,
    slug VARCHAR(255) NOT NULL UNIQUE,
    title VARCHAR(255) NOT NULL,
    body TEXT NOT NULL DEFAULT '',
    meta_description VARCHAR(320),
    published BOOLEAN NOT NULL DEFAULT TRUE,
    show_in_footer BOOLEAN NOT NULL DEFAULT TRUE,
    sort INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE announcements (
    id BIGSERIAL PRIMARY KEY,
    slug VARCHAR(255) NOT NULL UNIQUE,
    title VARCHAR(255) NOT NULL,
    body TEXT NOT NULL DEFAULT '',
    published BOOLEAN NOT NULL DEFAULT TRUE,
    published_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE activity_log (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT REFERENCES users(id) ON DELETE SET NULL,
    actor_id BIGINT REFERENCES users(id) ON DELETE SET NULL,
    action VARCHAR(60) NOT NULL,
    description TEXT NOT NULL,
    ip_address VARCHAR(64),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX activity_log_user_index ON activity_log (user_id, created_at);
"#
    )
    .unprepared()
    .await?;

    Ok(())
}
