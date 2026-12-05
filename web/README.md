# Forja web client

React 19 + TypeScript + Vite single-page client for the Forja server. It talks only to the JSON API described in `docs/03-api.md`.

Everything runs in Docker through the Makefile at the repository root; nothing is installed on the host.

| Command | What it does |
|---|---|
| `make web-install` | Installs dependencies with pnpm (through corepack, version pinned in `package.json`). |
| `make web-dev` | Vite dev server on `WEB_DEV_PORT` (default 5190), proxying `/api` to `FORJA_SERVER` (default `http://127.0.0.1:8090`). |
| `make web-check` | `tsc -b`, ESLint with zero warnings, and a production build. |
| `make web-build` | Production build into `web/dist`, which `make serve` hands to the Rust server (SPA fallback to `index.html`). |

Start the server first (`make serve`), then either open the server directly after `make web-build`, or run `make web-dev` and open `http://127.0.0.1:5190`.

## Layout

- `src/api` — HTTP client, response types, one module per endpoint family, query keys.
- `src/hooks` — TanStack Query hooks and small shared hooks.
- `src/expressions` — evaluator for the compiled `invisible` / `readonly` / `required` / `column_invisible` expressions.
- `src/shell` — top bar, sidebar menu, breadcrumbs, session guard.
- `src/pages` — route screens.
- `src/views` — list, kanban and form renderers; `views/form/nodes` has one renderer per arch tag and `views/form/widgets` one widget per field type.
- `src/ui` — the few primitives (Button, inputs, Dialog, Skeleton, toasts).
- `src/i18n` — UI chrome strings (`es.json` default, `en.json`). Labels from the server arrive already translated.

Theme tokens (colors, type scale, radii) are defined once in `src/index.css`; Tailwind's default palette is disabled so only those tokens can be used.
