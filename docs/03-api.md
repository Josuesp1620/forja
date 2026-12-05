# 03 · API v1

JSON over HTTP, served by `crisol serve` (crate `crisol-server`). One database per server process in phase 1. Every endpoint except login and the OpenAPI document needs the session cookie `crisol_session` (HttpOnly, SameSite=Lax), set by login.

## Errors

Any failure answers with a status code and:

```json
{ "error": { "code": "access_denied", "message": "You may not write res.partner" } }
```

| Status | `code` |
|---|---|
| 400 | `bad_request` (malformed JSON, invalid domain) |
| 401 | `not_authenticated` |
| 403 | `access_denied` |
| 404 | `not_found` (unknown model, method, view or record) |
| 422 | `validation` (required field, bad selection, computed field written, a constraint of the model) |
| 500 | `internal` |

Constraint messages that modules declare as code terms come in the user's language (`docs/07-translations.md`): `'new' está reservado y no se puede usar como ruta.` for a user in `es_PE`.

## Session

`POST /api/v1/session/login` with `{ "login": "admin", "password": "..." }` → 200 + cookie, body = session info (below). Wrong credentials → 401.

`POST /api/v1/session/logout` → 204, cookie cleared.

`GET /api/v1/session` → session info:

```json
{
  "user": { "id": 2, "name": "Administrator", "login": "admin", "lang": "es_PE" },
  "company": { "id": 1, "name": "My Company" },
  "companies": [{ "id": 1, "name": "My Company" }],
  "groups": ["base.group_user", "base.group_system"]
}
```

## Menus and actions

`GET /api/v1/menus` → the menu tree the user may see, with menu and action names in the user's language (translatable fields). Root menus are the apps of the home screen and carry `icon` (a Lucide icon name, e.g. `users`) and `color` (hex); children have both `null`:

```json
[
  { "id": 1, "name": "Contacts", "sequence": 10, "icon": "users", "color": "#0d7680", "action": null, "children": [
      { "id": 2, "name": "Contacts", "sequence": 10, "children": [],
        "action": { "id": 5, "xml_id": "base.action_partners", "path": "contacts", "name": "Contacts", "model": "res.partner",
                    "view_modes": ["kanban", "list", "form"], "domain": [], "context": {} } }
  ]}
]
```

`GET /api/v1/actions` → every window action the user may open (its model is readable), in a menu or not, with the same fields as the menu's `action`, ordered by id. The web client resolves the paths of its URLs with it.

- `path` is the readable segment of the web client URL (`/crisol/contacts`), Odoo's `ir.actions.act_window.path`. Every window action has one: it is required and unique, matches `[a-z][a-z0-9_-]*`, may not be `new` and may not start with `m-` or `action-` (Odoo's reserved prefixes). The shipped ones follow Odoo 19's names: `contacts`, `companies`, `users`, `roles`, `privileges`, `approvals`, `delegations`, `teams`, `access-rights`, `restrictions`, `field-access`, `access-explain`, `permission-history`, `currencies`, `currency-rates`, `countries`, `country-states`, `country-groups`, `languages`, `sequences`, `audit-log`, `apps`.
- `xml_id` is the action's external identifier (`module.name`), `false` for actions created through the API.

## Model metadata

`GET /api/v1/models/{model}/fields` → every field the user may read (sensitive fields are never listed), with `string`, `help` and option labels read from `ir.model.fields` and `ir.model.fields.selection` in the user's language:

```json
{
  "name":       { "type": "char", "string": "Name", "help": "...", "required": true, "readonly": false },
  "state":      { "type": "selection", "string": "Status", "selection": [["draft", "Quotation"], ["sale", "Sales order"]], ... },
  "partner_id": { "type": "many2one", "string": "Customer", "relation": "res.partner", ... },
  "order_line": { "type": "one2many", "string": "Lines", "relation": "sale.order.line", ... }
}
```

`GET /api/v1/models/{model}/views/{type}` with `type` in `list`, `form`, `kanban`, `search` (and the client-drawn `permission_matrix`, `field_matrix`, `access_explain`, whose arch is an empty root) → the primary view of that type (lowest priority, no `inherit_id`) with every extension applied, each view translated term by term into the user's language, as a JSON tree:

```json
{ "xml_id": "base.view_partner_form", "arch": { "tag": "form", "attrs": { "string": "Contact" }, "children": [ { "tag": "field", "attrs": { "name": "name" }, "children": [] } ] } }
```

Text nodes appear as `{ "text": "..." }`. Attributes `invisible`, `readonly`, `required` and `column_invisible` hold a compiled expression as a JSON string:

- `{"field":"is_company"}` — value of a field of the record
- `{"value":false}` — literal (string, number, boolean, null)
- `{"list":["draft","sent"]}` — list literal
- `{"op":"not","operand":E}`
- `{"op":"and"|"or","left":E,"right":E}`
- `{"op":"=="|"!="|"<"|"<="|">"|">="|"in"|"not in","left":E,"right":E}`

Truthiness follows Python: `false`, `null`, `0`, `""` and `[]` are false. A many2one value counts by its id. When there is no view of a type, a default one is generated from the fields (`name` first).

## Records

All record endpoints are `POST` with a JSON body.

`/api/v1/models/{model}/search_read`

```json
{ "domain": [["name", "ilike", "acme"]], "fields": ["name", "partner_id"], "order": "name", "limit": 80, "offset": 0 }
```
→ `{ "records": [ { "id": 7, "name": "Acme", "partner_id": [3, "Beta"] } ], "total": 1 }`

Value encoding in responses: empty values are `false` (Odoo style); many2one is `[id, "display name"]`; one2many and many2many are id lists; monetary is a decimal string (`"590.00"`); date `"2026-12-05"`; datetime RFC 3339 UTC.

`/api/v1/models/{model}/read` `{ "ids": [7], "fields": [] }` → `{ "records": [...] }` (empty `fields` = every readable field).

`/api/v1/models/{model}/create` `{ "values": { "name": "Acme" } }` → `{ "id": 8 }`

`/api/v1/models/{model}/write` `{ "ids": [8], "values": { "city": "Lima" } }` → `{ "ok": true }`

`/api/v1/models/{model}/unlink` `{ "ids": [8] }` → `{ "ok": true }`

Value encoding in requests: `false` clears a field; many2one takes an id; many2many takes the full list of ids; monetary accepts a number or a decimal string.

`/api/v1/models/{model}/name_search` `{ "query": "ac", "limit": 8 }` → `{ "results": [[7, "Acme"]] }` (for many2one inputs).

`/api/v1/models/{model}/call/{method}` `{ "ids": [7], "arguments": {} }` → `{ "result": ... }`. Only methods exposed with `#[api(read)]` or `#[api(write)]`; form buttons `<button name="archive" type="object"/>` use it.

## Grouping

`/api/v1/models/{model}/read_group`

```json
{ "domain": [], "groupby": "country_id", "aggregates": ["amount_total"] }
```
→
```json
{
  "groups": [
    { "value": [1, "Peru"], "label": "Peru", "count": 4, "aggregates": { "amount_total": 4250.0 },
      "domain": [["country_id", "=", 1]] },
    { "value": false, "label": "None", "count": 2, "aggregates": { "amount_total": 0 }, "domain": [["country_id", "=", false]] }
  ],
  "totals": { "count": 6, "aggregates": { "amount_total": 4250.0 } }
}
```

`groupby` accepts char, selection, boolean, many2one (value `[id, "name"]`) and date fields (`"date_order:month"`, value `"2026-12"`). `aggregates` lists integer, float and monetary fields; they are summed. Each group's `domain` lists its records when combined with the request domain. Groups are ordered by label, empty values last.

## History

`/api/v1/models/{model}/history` `{ "id": 7 }` → the audit trail of one record, newest first:

```json
{ "entries": [
  { "id": 31, "date": "2026-12-05T15:02:11Z", "user": [1, "Administrator"], "operation": "write", "method": false,
    "changes": [ { "field": "city", "label": "City", "old": "Lima", "new": "Arequipa" } ] },
  { "id": 12, "date": "2026-12-05T14:58:03Z", "user": [1, "Administrator"], "operation": "create", "method": false, "changes": [] }
] }
```

`old` and `new` are display strings (selection labels, many2one names, formatted numbers), `false` when empty. Labels are translated.

## Search views

Besides `<field>`, the search arch may contain predefined filters and groupings, rendered in the search menu:

```xml
<search>
    <field name="name"/>
    <filter name="companies" string="Companies" domain='[["is_company", "=", true]]'/>
    <filter name="people" string="People" domain='[["is_company", "=", false]]'/>
    <separator/>
    <filter name="archived" string="Archived" domain='[["active", "=", false]]'/>
    <group>
        <filter name="group_city" string="City" group_by="city"/>
        <filter name="group_country" string="Country" group_by="country_id"/>
    </group>
</search>
```

`domain` is JSON (not Python). Filters between two separators are OR-combined, groups of filters are AND-combined (Odoo semantics). `group_by` filters live in `<group>`.

## Access

Permissions are `crisol.grant` records (`docs/08-permissions.md`) enforced by the ORM on every endpoint, plus the multi-company rule. Refusals answer `403 access_denied`; an operation that needs an approval answers `403` with `"code": "approval_required"` and the stored request's `approval_id`. Fields hidden to the user are left out of `fields`, views, reads and exports; read-only ones come with `"readonly": true`. Every create, write, unlink, export, import and method call through the API is written to `audit.log`.

`/api/v1/models/{model}/export` `{ "ids": [7], "fields": ["name"] }` → `{ "records": [...] }`, needs `export` on every record.

`/api/v1/models/{model}/import` `{ "rows": [{ "name": "Acme" }] }` → `{ "ids": [8] }`, needs `import` and `create`.

## Permissions

- `GET /api/v1/permissions/operations/{model}` → `[{ "name": "read", "method": false, "description": false }, { "name": "approve", "method": "action_approve", "description": "Approve the request..." }]`.
- `POST /api/v1/permissions/explain` `{ "user_id": 5, "model": "res.partner", "operation": "write", "record_id": 7 }` → `{ "decision": "approval", "reason": "approval", "deciding_grant_ids": [56], "grants": [...], "fields": [["vat", "hidden"]] }`.
- `POST /api/v1/permissions/simulate` `{ "user_id": 5, "models": [] }` → `{ "user_id": 5, "models": [{ "model": "res.partner", "operations": ["read", "write"], "limited": ["write"], "fields": [["vat", "hidden"]] }] }`.
- `GET /api/v1/permissions/grants/{id}/review` → `{ "condition": "...", "uses_index": true, "total_cost": 8.27, "scans": [["Index Scan", "res_partner"]] }`.
- `GET /api/v1/permissions/privileges` → `{ "categories": [{ "id": 1, "name": "User types", "privileges": [{ "id": 1, "name": "User type", "groups": [...] }] }], "other_groups": [...] }`.

Explain, simulate and review need read access to `crisol.grant`. Those users may also send `X-Crisol-Simulate-User: <user id>` with any request to see the answer of another user; such requests are always rolled back.

## OpenAPI

`GET /api/openapi.json` describes these endpoints.
