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

## Deploy with Aeflow

[Deploy to Aeflow](https://cloud.aeflow.com/deploy?repository=https://github.com/cloudonex/hostbilling)

Aeflow reads [`deploy.aeflow.json`](deploy.aeflow.json): it creates the PostgreSQL database, writes the environment, builds the app, starts the queue worker and the scheduler, and gives you a link to create your administrator account.

Installing it yourself instead? Set `SETUP_TOKEN` in `.env` to a long random value, then open `/setup/<token>` once to create the first administrator. The page closes as soon as an administrator exists.

## Selling applications hosted on Aeflow

The Aeflow provisioning module sells applications as hosting: each paid order becomes an application on one of your Aeflow servers, built and deployed from a public GitHub repository's `deploy.aeflow.json`.

1. In Aeflow, create an API token that can make changes (Settings, Agent access).
2. In HostBilling, add a server under Servers & modules with the module **Aeflow**: the panel's address, the Aeflow server's ID (from its address, `/servers/<ID>`) and the token. **Test connection** checks all three.
3. Give a product the module **Aeflow**, that server, and the repository, such as `https://github.com/cloudonex/hostbilling` (`#branch` for a branch other than `main`). Products that require a domain use the client's domain for the application. Custom fields named like the file's `inputs` (for example `APP_NAME`) answer them.

Suspending a service pauses the application, so visitors see a "back shortly" page; unsuspending serves it again, and terminating deletes it. Clients see whether their application is building, live or paused, and its welcome link, such as the page for creating the first administrator.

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
