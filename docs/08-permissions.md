# 08 · Permissions

Crisol's permission engine goes beyond Odoo 20's `ir.access`: besides roles and models it grants to users, per field, per named action, within limits that ask for approval, for a period of time and by delegation, and it answers "why" for any decision. Everything is enforced by the ORM on every path, compiled to one SQL predicate per user, model and operation, and cached.

## Data model

| Model | What it holds |
|---|---|
| `res.groups` | Roles (Odoo's groups): `name`, `privilege_id`, `sequence`, `comment`, `share`, `implied_ids`, `user_ids`. |
| `res.groups.privilege` | One line of the user form, whose options are its roles, lowest first (Odoo 19). `category_id` is its application. |
| `ir.module.category` | Applications privileges are grouped by (User types, Master Data, Administration...). |
| `crisol.grant` | A permission: `model` (or `*`), `effect` (`allow`, `restrict`, `deny`), subject (`group_id`, `user_id`, or neither for everyone), `operations`, `scope`, `related_field`, `domain`, `date_from`/`date_to`, `active`, `note`, `condition_ids`. |
| `crisol.condition` | A limit of a grant for one operation: `rule` (a domain the records must meet) and `otherwise` (`deny` or `approval`, with `approver_group_id` / `approver_user_id`). |
| `crisol.field.access` | `hidden`, `readonly` or `editable` for a field of a model, for a role, a user or everyone, with validity dates. |
| `crisol.delegation` | `delegator_id` lends their roles (all, or `group_ids`) to `delegate_id` from `date_from` to `date_to`; `include_approvals` lets the delegate approve for them. |
| `crisol.approval` | An operation waiting for an approver: model, records, operation, method and payload, requester, approver, conditions, state (`pending`, `approved`, `rejected`, `cancelled`, `done`), decision. |
| `crisol.team` | A leader and members, for the `team` scope. |
| `crisol.share` | A record shared with a user or a role, for the `shared` scope. |
| `crisol.permission.state` | The permission generation, see "Cache". |

## Operations

`read`, `create`, `write`, `unlink`, `archive` (writing `active` alone), `export`, `import`, `print`, and the named operations of model methods:

```rust
#[api(write, permission = "sale.order.confirm")]
async fn action_confirm(environment: &mut Environment, records: RecordSet, arguments: Value) -> Result<Value, OrmError> { .. }
```

A grant gives `confirm` on `sale.order` with `operations = "read,write,confirm"`; `*` gives every operation. Methods without a named permission need `read` or `write` after their exposure. `GET /api/v1/permissions/operations/{model}` lists a model's operations.

## How a decision is made

1. **Subject**: the user, their roles (with `implied_ids`), the roles of current delegations, the users whose direct grants they hold (themselves and their delegators) and their teams. One query per request.
2. **Operation**: a grant of the subject must give it. Without one the operation is refused on the whole model (`OperationDenied`).
3. **Records**: grants are combined with OR; restrictions (`restrict`: only records in scope) and prohibitions (`deny`: never records in scope) are combined with AND and always win. A prohibition without scope nor domain refuses the operation on the model.
4. **Fields**: hidden fields leave reads, searches, groupings, exports, metadata and views; read-only fields refuse writes. A user's own entries win over their roles', which win over everyone's; at the same level the most permissive wins.
5. **Conditions**: a grant's conditions on the operation are part of its records. Records that fail only conditions with `otherwise = approval` raise `ApprovalRequired`; the API stores a `crisol.approval` and answers `403 approval_required` with `approval_id`.

The multi-company rule (`company_id` empty or in the user's companies) applies on top, as before.

### Attachments

`ir.attachment` records point at any model (`res_model`, `res_id`), which no scope can follow, so `AttachmentRule` adds Odoo's attachment rules to every rule of `ir.attachment` compiled from its grants: public attachments for `read`, attachments of no record for their creator (every one for `base.group_system`), and the attachments of a record when the record passes the user's rule of its model (`read` for `read`, `export` and `print`; `write` for every other operation), one subquery per model whose rule limits records. `checksum`, `file_size`, `mimetype`, `res_field` and `access_token` are read-only for everyone.

### Scopes

| Scope | Records |
|---|---|
| `all` | every record |
| `company` | `company_id` is the user's current company or empty (models without `company_id`: all) |
| `own` | the owner field is the user: `#[model(owner = "..")]`, else `user_id` (to `res.users`), else `create_uid`; `res.users` uses `id` |
| `team` | the owner is a member of a team the user leads or belongs to |
| `shared` | shared with the user or one of their roles through `crisol.share` |
| `related` | the record of the many2one `related_field` passes the same user's rule (read for `read`/`export`/`print`, write otherwise), like Odoo 20's `access` domain operator; up to four levels |

`domain` limits any scope further. It is a JSON domain where `${user_id}`, `${partner_id}`, `${company_id}`, `${company_ids}`, `${group_ids}`, `${user_ids}` (the user and who delegated approvals to them), `${team_user_ids}` and `${today}` are replaced. Domains and conditions are validated when they are written (model, fields, operators, operations), and `GET /api/v1/permissions/grants/{id}/review` shows the compiled SQL and whether PostgreSQL's plan reads the whole table.

## Enforcement

The ORM checks an `AccessPolicy` (`crisol-orm`), implemented by `PermissionPolicy` (`crisol-security`), on its public API: `search`, `search_count`, `read_group`, `name_search`, `read`, `write` (with `archive`), `create`, `unlink`, method calls and `ensure_operation` (export, import, print, named operations). Searches add the predicate to their `WHERE`; reads, writes and unlinks check the ids with the company rule in the same query; creates and writes check the records after the change, in the same transaction. Display names of linked records are read as the superuser, as Odoo does.

An environment without policy is the superuser (installation, command line, tests). `environment.enter_sudo()` / `leave_sudo()` run code as the superuser; the ORM uses it for its own work (delegated parents, one2many children, recomputations). Approving a request runs the operation with the requester's policy (`AccessPolicy::for_user`) and the approved records let through (`GrantedApproval`).

The server builds the policy of every request; views lose hidden fields, mark read-only ones, and lose buttons whose method the user may not run and elements whose `groups="module.group"` they lack. Menus show the actions whose model the user may read.

## Cache

Per process, `PermissionEngine` keeps the compiled grants, field access and rules per subject, company, language, day and model. Each entry belongs to a permission generation: base's change observer increments `crisol.permission.state.generation` in the same transaction as any change to roles, users, grants, conditions, field access, delegations or teams, and every request reads it with its subject, so all processes recompile after a change. A request that changes permissions compiles from its own transaction and keeps those rules to itself until it commits.

With a warm cache a permission check costs no query: a search is one query, a read one check (merged with the company rule) plus the read.

## Explain, simulate and history

- `POST /api/v1/permissions/explain` `{ "user_id", "model", "operation", "record_id"? }` → the decision (`allowed`, `denied`, `approval`), its reason (`granted`, `no_grant`, `prohibited`, `outside_scope`, `company`, `condition`, `approval`), the deciding grants and every grant of the model with whether it applies to the user, gives the operation, covers the record and which conditions it meets, plus the restricted fields.
- `POST /api/v1/permissions/simulate` `{ "user_id", "models"? }` → per model, the operations the user may do (and which are limited to some records) and the restricted fields.
- `X-Crisol-Simulate-User: <id>` makes any request run as another user, for users who may read permissions; the transaction is always rolled back. The web client's "See as this user" uses it.
- Every API change to roles, users, grants, conditions, field access, delegations, teams and shares is in `audit.log`; the "Permission History" action lists them.

## Odoo import

Data files named `ir.model.access.csv` or `ir.access.csv`, and `ir.rule`, `ir.access` or `ir.model.access` records in XML data files, are turned into grants when a module is installed; `crisol permission-import --module my_module files...` does the same on a database.

| Odoo | Crisol |
|---|---|
| `ir.model.access` row | `allow` grant of the group (everyone without group): read → `read`, write → `write,archive`, create → `create,import`, unlink → `unlink` |
| global `ir.rule` | `restrict` grant with the translated domain |
| group `ir.rule` | `allow` grant per group with the domain; its operations are taken out of that group's imported access grants on the model, as Odoo 20 merged them |
| `ir.access` with group / without | `allow` / `restrict` grant; `[(field, 'access', op)]` becomes the `related` scope |

Python domains are translated (`user.id`, `uid`, `company_ids`, `user.partner_id.id`, `user.company_id.id`, `user.groups_id.ids`, literals, tuples, `&`, `|`, `!`); a domain that cannot be translated leaves the grant inactive with the reason in `note`. A group rule whose group has no access row on the model gives its operations and is reported for review.

## Screens

| Screen | URL | Menu |
|---|---|---|
| Roles | `/crisol/roles` | Settings ▸ Users & Companies ▸ Roles |
| Privileges | `/crisol/privileges` | Settings ▸ Users & Companies ▸ Privileges |
| Approvals inbox | `/crisol/approvals` | Settings ▸ Users & Companies ▸ Approvals |
| Delegations | `/crisol/delegations` | Settings ▸ Users & Companies ▸ Delegations |
| Teams | `/crisol/teams` | Settings ▸ Users & Companies ▸ Teams |
| Permission matrix (roles × operations of a model, editable) | `/crisol/access-rights` | Settings ▸ Technical ▸ Security ▸ Access Rights |
| Restrictions and prohibitions | `/crisol/restrictions` | Settings ▸ Technical ▸ Security ▸ Restrictions |
| Field matrix (fields × roles) | `/crisol/field-access` | Settings ▸ Technical ▸ Security ▸ Field Access |
| Explain and simulate | `/crisol/access-explain` | Settings ▸ Technical ▸ Security ▸ Explain Access |
| Permission history | `/crisol/permission-history` | Settings ▸ Technical ▸ Security ▸ Permission History |

The user form's "Access Rights" tab shows the privileges of every application as Odoo 19 does (`<field name="group_ids" widget="user_privileges"/>`).

## Limits

- Conditions are domains on the records; conditions on the time of day are not supported.
- Role membership has no validity dates: give a role's grants validity dates, or use a delegation.
- Grants on every model (`*`) take no domain, condition nor related scope.
- `print` is enforced by `ensure_operation` for the report engine to come.
- Access and validation errors of the engine are English messages; only constraint messages declared as code terms are translated.
