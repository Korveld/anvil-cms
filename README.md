# Anvil CMS

**Anvil** is a WordPress-style content management system written in Rust on top of [Laravel for Rust](https://laravel.com/rust/docs). The name comes from the anvil that sites are forged on.

> ⚠️ Anvil is in early development and is not ready for production use.

## Why

WordPress is convenient, but its usual weak spots (vulnerable plugins, XSS, SQL injection, a poorly protected admin panel) show up on site after site. Anvil keeps the familiar WordPress model of posts, pages, categories, media, themes and plugins, and makes **security the default behavior** rather than something you bolt on with plugins.

## Planned features

- **Content**: posts and hierarchical pages, categories and tags, scheduled publishing.
- **Admin panel**: content management, media library, users and roles (admin / editor / author), site settings.
- **Themes**: a theme is a folder of MiniJinja templates and static assets, switchable from the admin panel.
- **Security**: argon2 password hashing, rate limiting and TOTP two-factor authentication on login, CSRF protection, CSP and other security headers, HTML sanitization, safe file uploads, and an audit log.
- **Extensibility**: core hooks and events, sandboxed WebAssembly plugins (Extism) with explicit permissions, and a REST API for headless mode.
- **SEO**: sitemap.xml, RSS, Open Graph and canonical URLs.
- **Deployment**: a single binary, a Docker image, migrations on startup and a health-check endpoint.
- **WordPress migration**: WXR import and redirects from old WordPress URLs.

## Stack

| Layer | Technology |
| --- | --- |
| Backend | Rust, [Laravel for Rust](https://laravel.com/rust/docs) |
| Database | PostgreSQL |
| Templates | MiniJinja |
| Admin panel | MiniJinja + Alpine.js / htmx; the content editor is an Inertia + React page |
| Plugins | WebAssembly via [Extism](https://extism.org) |

## Roadmap

| Stage | Scope | Status |
| --- | --- | --- |
| 0 | Setup: project scaffold, Docker, CI | 🚧 In progress |
| 1 | Core: users, roles, posts, pages, taxonomies | ⏳ Planned |
| 2 | Admin panel and media | ⏳ Planned |
| 3 | Public site and themes | ⏳ Planned |
| 4 | Security hardening | ⏳ Planned |
| 5 | Extensibility: hooks, plugins, REST API | ⏳ Planned |
| 6 | Deployment | ⏳ Planned |

## Branches and versions

- `main` holds the project overview and, later, stable releases.
- Development happens in version branches: `0.0.1`, `0.0.2`, and so on.

## License

Anvil CMS is free and open-source software licensed under the [GNU Affero General Public License v3.0 or later](LICENSE) (AGPL-3.0-or-later).

In short: you can use, study, modify and share Anvil freely. If you run a modified version of Anvil as a network service, you must offer its source code to the users of that service.

Plugins and themes that use only Anvil's public extension interfaces are covered by an [additional permission](LICENSE-EXCEPTION.md): their authors may license them however they like, including commercially.
