# Crisol web client

Angular 22 single-page client for the Crisol server. It talks only to the JSON API described in `docs/03-api.md` and renders every screen from the server's menus, fields and view archs.

Everything runs in Docker through the Makefile at the repository root; nothing is installed on the host.

| Command            | What it does                                                                                                                                     |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `make web-install` | Installs dependencies with pnpm (through corepack, version pinned in `package.json`).                                                            |
| `make web-dev`     | Angular dev server on `WEB_DEV_PORT` (default 5190), proxying `/api` to `CRISOL_SERVER` (default `http://127.0.0.1:8090`, see `proxy.conf.mjs`). |
| `make web-build`   | Production build into `web/dist` (`index.html` at its root), which `make serve` hands to the Rust server.                                        |
| `make web-test`    | Unit tests (Vitest through the Angular CLI).                                                                                                     |
| `make web-format`  | Formats the sources with Prettier.                                                                                                               |
| `make web-check`   | Prettier, ESLint, type check, unit tests and production build, with zero warnings.                                                               |

## Stack

Angular 22 (standalone components, zoneless, signals, new control flow), TypeScript 6.0 strict, TanStack Query for all server state, `@angular/aria` and the CDK for menus, tabs and dialogs, Lucide icons through `@lucide/angular`, Tailwind CSS 4 restricted to the design tokens, Transloco for the UI chrome (Spanish by default, English).

## Layout

```
src/
  styles/        tokens.css (the only colors, type scale, radii and shadows) and utilities.css
  app/
    core/        api (client, errors, endpoint services, response types), session, i18n,
                 expressions (invisible/readonly/required), format, layout, preferences
    design/      presentational components without business logic (button, input, menu, tabs, toast…)
    shell/       app shell, navbar, systray, home launcher, command palette (Ctrl K), menu store
    views/       control panel and search, list, kanban, form (nodes, widgets, statusbar), chatter, settings
    pages/       one component per route
```

## Conventions

- File names in camelCase, classes in PascalCase without suffixes, selectors `crisol-` + kebab case.
- One component, service or type family per file; templates inline up to about 40 lines, otherwise a sibling `.html`.
- `input()`, `output()`, `model()`, `inject()`, `computed()`; OnPush everywhere; no manual subscriptions in components.
- No component stylesheets: Tailwind classes built only from the tokens. Every visible string goes through Transloco.
- Type assertions live only in `core/api/narrow.ts`, where the server JSON is trusted to match the contract.

Form views are metadata driven: the edited values are one signal map keyed by field name (`views/form/formState.ts`) and each field type has a widget in `views/form/widgets/widgetRegistry.ts`, checked against the API's field types at compile time.
