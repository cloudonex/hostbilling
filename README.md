# CloudOnex HostBilling: open-source billing and client management for web hosting companies

[![Live demo](https://img.shields.io/badge/live%20demo-hostbilling--demo.cloudonex.com-0f172a)](https://hostbilling-demo.cloudonex.com/login)
[![License: AGPL v3](https://img.shields.io/badge/license-AGPL--3.0-blue)](LICENSE)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-b7410e)](https://www.rust-lang.org)
[![Deploy to Aeflow](https://img.shields.io/badge/deploy-Aeflow-0f172a)](https://cloud.aeflow.com/deploy?repository=https://github.com/cloudonex/hostbilling)

CloudOnex HostBilling is a free, self-hosted **web hosting billing and automation platform**, an open-source alternative to WHMCS and Blesta. Sell shared hosting, WordPress hosting, VPS, domains, licences and services from your own storefront. Invoice clients, take payments, provision accounts and answer support tickets, all from one fast app built with [Laravel for Rust](https://laravel.com/rust/docs), Inertia, React and Tailwind CSS.

**[Try the live demo](https://hostbilling-demo.cloudonex.com/login)** · [Features](#features) · [Screenshots](#screenshots) · [Deploy in one click](#deploy-in-one-click-with-aeflow) · [Install it yourself](#install-it-yourself)

![The CloudOnex HostBilling storefront, with hosting plans and a domain search](docs/screenshots/storefront.jpg)

## Live demo

Explore a fully stocked hosting company, with about a year of clients, services, invoices, payments, quotes and support tickets:

| Area | Link | Email | Password |
| --- | --- | --- | --- |
| Website | [hostbilling-demo.cloudonex.com](https://hostbilling-demo.cloudonex.com) | | |
| Admin panel | [Sign in](https://hostbilling-demo.cloudonex.com/login) | `admin@cloudonex.com` | `demo1234` |
| Client area | [Sign in](https://hostbilling-demo.cloudonex.com/login) | `client@example.com` | `demo1234` |

The sign-in page also has one-click **Admin area** and **Client area** buttons. The demo resets to fresh data every hour. Because everyone shares it, uploads, emails, language changes, account and staff changes, servers, custom code and feature switches are turned off.

## Features

### Storefront, cart and checkout
- Hosting plans, domains, services, software licences and downloads, grouped into product pages.
- Domain search and registration, transfer and renewal pricing for any TLD.
- Coupons, quantities, billing cycles (monthly to multi-year), setup fees and checkout questions.
- A block-based website builder with pages, menus, announcements, a media library (local disk or S3) and branding (logo, colours, fonts).

### Billing and payments
- Invoices and quotes with branded PDF downloads, sequential numbering and email delivery.
- Payments with **Stripe**, **PayPal** and manual bank transfer, plus account credit that clients top up in advance.
- Automatic renewal invoices, suspensions and terminations from a daily billing run, and one-click payment reminders.
- Taxes by country and region, with **EU VAT validation (VIES)**, GSTIN checks and reverse charge.

### Provisioning and automation
- **cPanel/WHM** account creation, suspension and termination.
- The **Aeflow** module, which sells hosted applications built from any GitHub repository.
- Instant delivery of licence keys and downloads, and branded welcome emails.

### Client area
- Services, domains, invoices, quotes, downloads, support tickets and account settings, in the client's own language.
- An affiliate program that pays commission on referred orders.

### Support desk and help centre
- Support tickets with departments, attachments, canned replies, internal notes and staff assignment.
- A searchable knowledge base, with categories, sections and articles clients can rate.

### Admin and team
- A dashboard with revenue, recurring income, unpaid invoices and orders that need attention.
- Search across clients, invoices, orders, services, domains, quotes and tickets (<kbd>⌘K</kbd>).
- Staff roles with fine-grained permissions, an audit log of every change, and sign-in as a client.
- **Choose features:** switch off affiliates, quotes, tickets, the help centre, announcements or account credit if you don't use them.
- Custom code for analytics and chat widgets on the website and client area.

### Languages
- English, Spanish, French, German, Portuguese, Bengali and Arabic (right to left).
- Translatable products and pages, a visitor language switcher and a language choice for each user.

## Screenshots

| Admin dashboard | Invoices |
| --- | --- |
| ![HostBilling admin dashboard with revenue, recurring income and unpaid invoices](docs/screenshots/admin-dashboard.jpg) | ![HostBilling invoice list with paid, unpaid and overdue invoices](docs/screenshots/admin-invoices.jpg) |

| Client area | Storefront |
| --- | --- |
| ![HostBilling client area with services, domains and account credit](docs/screenshots/client-area.jpg) | ![HostBilling hosting storefront with domain search](docs/screenshots/storefront.jpg) |

## Why HostBilling?

- **Free and open source:** no per-client licence fees, and the full source code is yours to audit and extend.
- **Fast:** a compiled Rust backend with a single-page React interface.
- **Self-hosted:** your clients' data stays on your own server.
- **Ready to sell on day one:** storefront, billing, provisioning and support in one app, without plugins.

## Deploy in one click with Aeflow

[Deploy to Aeflow](https://cloud.aeflow.com/deploy?repository=https://github.com/cloudonex/hostbilling)

Aeflow reads [`deploy.aeflow.json`](deploy.aeflow.json): it creates the PostgreSQL database, writes the environment, builds the app, starts the queue worker and the scheduler, and gives you a link to create your administrator account.

## Install it yourself

### Requirements

- Rust 1.99 or later
- Node.js 22.18 or later
- PostgreSQL
- Redis (optional, for queues and cache)

### Getting started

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

To create the first administrator on a fresh install instead of seeding, set `SETUP_TOKEN` in `.env` to a long random value, then open `/setup/<token>` once. The page closes as soon as an administrator exists.

### Run your own demo

Set `DEMO_MODE=true`, run `cargo run -- db:seed demo` for the CloudOnex demo data, and schedule `cargo run -- demo:reset` (for example hourly) to start fresh. Demo mode turns off uploads and the other settings listed under [Live demo](#live-demo).

## Selling applications hosted on Aeflow

The Aeflow provisioning module sells applications as hosting: each paid order becomes an application on one of your Aeflow servers, built and deployed from a public GitHub repository's `deploy.aeflow.json`.

1. In Aeflow, create an API token that can make changes (Settings, Agent access).
2. In HostBilling, add a server under Servers & modules with the module **Aeflow**: the panel's address, the Aeflow server's ID (from its address, `/servers/<ID>`) and the token. **Test connection** checks all three.
3. Give a product the module **Aeflow**, that server, and the repository, such as `https://github.com/cloudonex/hostbilling` (`#branch` for a branch other than `main`). Products that require a domain use the client's domain for the application. Custom fields named like the file's `inputs` (for example `APP_NAME`) answer them.

Suspending a service pauses the application, so visitors see a "back shortly" page; unsuspending serves it again, and terminating deletes it. Clients see whether their application is building, live or paused, and its welcome link, such as the page for creating the first administrator.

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
