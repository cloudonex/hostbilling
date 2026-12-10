# CloudOnex HostBilling

Billing and client management for web hosting companies: a storefront, cart and checkout, a client area and an admin panel, built with [Laravel for Rust](https://laravel.com/rust/docs), Inertia, React and Tailwind CSS.

## Features

- **Storefront and checkout:** hosting plans, domains, services, licences and downloads, with coupons, taxes, quantities and checkout questions.
- **Billing:** invoices, quotes, payments (Stripe, PayPal and manual bank transfer), account credit, automatic renewals, suspensions and terminations.
- **Provisioning:** manual fulfilment and cPanel/WHM, instant delivery of licence keys and downloads, and branded welcome emails.
- **Client area:** services, domains, invoices, quotes, downloads and account settings.
- **Website builder:** block-based pages, announcements, a media library (local disk or S3) and branding (logo, colours and fonts).
- **Writing:** a visual markdown editor for descriptions, announcements, page text, notes and emails.
- **Languages:** English, Spanish, French, German, Portuguese, Bengali and Arabic (right to left), with translatable products and pages, a visitor language switcher and per-user language choice.
- **Affiliates:** referral tracking and commissions.

## Requirements

- Rust 1.99 or later
- Node.js 22.18 or later
- PostgreSQL
- Redis (optional, for queues and cache)

## Getting started

```bash
cp .env.example .env
```

Set `DATABASE_URL` in `.env`, then:

```bash
cargo run -- key:generate
cargo run -- migrate
cargo run -- db:seed
npm install
npm run dev
```

The seeder creates demo logins: `admin@example.com` and `client@example.com`, both with the password `password`. Change or remove them before going live.

To build the frontend for production, run `npm run build`.

## Development

```bash
cargo test
cargo clippy --all-targets
npm run check
npm run types:check
```

After changing any interface text, run `node scripts/i18n.mjs` to update `lang/en.json` and list what each language is missing.

## License

CloudOnex HostBilling is free software, licensed under the [GNU Affero General Public License v3.0](LICENSE). If you run a modified version for others over a network, you must make your source code available to its users.
