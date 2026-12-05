import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { Router } from '@angular/router';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { QueryClient, injectQuery } from '@tanstack/angular-query';
import { ErrorDescriber } from '../../core/api/errorDescriber';
import { PermissionApi } from '../../core/api/permissionApi';
import { RecordApi } from '../../core/api/recordApi';
import { Badge, type BadgeTone } from '../../design/badge/badge';
import { Icon } from '../../design/icon/icon';
import { Input } from '../../design/input/input';
import { Select, type SelectOption } from '../../design/select/select';
import { Skeleton } from '../../design/skeleton/skeleton';
import { ToastStore } from '../../design/toast/toastStore';
import { ActionStack } from '../../shell/router/actionStack';
import { CrisolUrl } from '../../shell/router/crisolUrl';
import type { ResolvedStackEntry } from '../../shell/router/resolvedStackEntry';
import { grantCovers, grantFields, toGrantRecord, type GrantRecord } from './grantRecord';
import type { PermissionSubject } from './permissionSubject';

/** One cell of the matrix: what a subject's grants give for one operation. */
interface MatrixCell {
  operation: string;
  tone: BadgeTone;
  label: string;
  grantIds: number[];
}

/**
 * Roles × operations of one model, editable: a click gives or takes an operation from the subject's own grant on
 * the model, the scope select changes its records, and restrictions and prohibitions show in their colors.
 */
@Component({
  selector: 'crisol-permission-matrix',
  imports: [Badge, Icon, Input, Select, Skeleton, TranslocoPipe],
  templateUrl: './permissionMatrix.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PermissionMatrix {
  static readonly grantModel = 'crisol.grant';
  static readonly scopes = ['all', 'company', 'own', 'team', 'shared', 'related'];

  private readonly recordApi = inject(RecordApi);
  private readonly permissionApi = inject(PermissionApi);
  private readonly queryClient = inject(QueryClient);
  private readonly transloco = inject(TranslocoService);
  private readonly toastStore = inject(ToastStore);
  private readonly errorDescriber = inject(ErrorDescriber);
  private readonly router = inject(Router);
  private readonly crisolUrl = inject(CrisolUrl);
  private readonly actionStack = inject(ActionStack);

  readonly trail = input.required<ResolvedStackEntry[]>();

  protected readonly model = signal('res.partner');
  protected readonly filter = signal('');
  protected readonly onlyGranted = signal(true);
  protected readonly saving = signal(false);

  private readonly modelsQuery = injectQuery(() =>
    this.recordApi.searchReadQuery('ir.model', {
      domain: [],
      fields: ['model', 'name'],
      order: 'model',
      limit: 2000,
      offset: 0,
    }),
  );
  private readonly rolesQuery = injectQuery(() =>
    this.recordApi.searchReadQuery('res.groups', {
      domain: [],
      fields: ['name', 'privilege_id'],
      limit: 2000,
      offset: 0,
    }),
  );
  private readonly usersQuery = injectQuery(() =>
    this.recordApi.searchReadQuery('res.users', { domain: [], fields: ['name'], limit: 2000, offset: 0 }),
  );
  private readonly grantsQuery = injectQuery(() =>
    this.recordApi.searchReadQuery(PermissionMatrix.grantModel, {
      domain: [['model', 'in', [this.model(), '*']]],
      fields: grantFields,
      limit: 2000,
      offset: 0,
    }),
  );
  private readonly operationsQuery = injectQuery(() => this.permissionApi.operationsQuery(this.model()));

  protected readonly loading = computed(
    () => this.grantsQuery.isPending() || this.operationsQuery.isPending() || this.rolesQuery.isPending(),
  );
  protected readonly modelOptions = computed<SelectOption[]>(() =>
    (this.modelsQuery.data()?.records ?? []).map((record) => ({
      value: String(record['model']),
      label: `${String(record['name'])} (${String(record['model'])})`,
    })),
  );
  protected readonly scopeOptions = computed<SelectOption[]>(() =>
    PermissionMatrix.scopes.map((scope) => ({
      value: scope,
      label: this.transloco.translate(`permissions.scope.${scope}`),
    })),
  );
  protected readonly operations = computed(() =>
    (this.operationsQuery.data() ?? []).map((operation) => operation.name),
  );
  private readonly grants = computed(() => (this.grantsQuery.data()?.records ?? []).map(toGrantRecord));

  protected readonly subjects = computed<PermissionSubject[]>(() => {
    const roles = (this.rolesQuery.data()?.records ?? []).map((record): PermissionSubject => {
      const privilege = record['privilege_id'];
      const prefix = Array.isArray(privilege) && typeof privilege[1] === 'string' ? `${privilege[1]} / ` : '';
      return { key: `role:${record.id}`, kind: 'role', id: record.id, name: `${prefix}${String(record['name'])}` };
    });
    const userNames = new Map(
      (this.usersQuery.data()?.records ?? []).map((record) => [record.id, String(record['name'])]),
    );
    const users = [...new Set(this.grants().flatMap((grant) => (grant.userId === null ? [] : [grant.userId])))].map(
      (id): PermissionSubject => ({ key: `user:${id}`, kind: 'user', id, name: userNames.get(id) ?? `#${id}` }),
    );
    const everyone: PermissionSubject = {
      key: 'everyone',
      kind: 'everyone',
      id: null,
      name: this.transloco.translate('permissions.everyone'),
    };
    const query = this.filter().trim().toLowerCase();
    return [everyone, ...roles, ...users].filter(
      (subject) =>
        (!this.onlyGranted() || this.grantsOf(subject).length > 0) &&
        (query === '' || subject.name.toLowerCase().includes(query)),
    );
  });

  protected grantsOf(subject: PermissionSubject): GrantRecord[] {
    return this.grants().filter((grant) =>
      subject.kind === 'everyone'
        ? grant.groupId === null && grant.userId === null
        : subject.kind === 'role'
          ? grant.groupId === subject.id
          : grant.userId === subject.id,
    );
  }

  /** The subject's grant on this very model that the matrix edits. */
  protected editableGrant(subject: PermissionSubject): GrantRecord | null {
    return (
      this.grantsOf(subject).find(
        (grant) => grant.model === this.model() && grant.effect === 'allow' && !grant.hasDomain,
      ) ?? null
    );
  }

  protected cell(subject: PermissionSubject, operation: string): MatrixCell {
    const covering = this.grantsOf(subject).filter((grant) => grantCovers(grant, operation));
    const prohibition = covering.find((grant) => grant.effect === 'deny');
    if (prohibition) {
      return {
        operation,
        tone: 'danger',
        label: this.transloco.translate('permissions.denied'),
        grantIds: [prohibition.id],
      };
    }
    const restriction = covering.find((grant) => grant.effect === 'restrict');
    const allows = covering.filter((grant) => grant.effect === 'allow');
    if (allows.length === 0) {
      return restriction
        ? {
            operation,
            tone: 'warning',
            label: this.transloco.translate('permissions.restricted'),
            grantIds: [restriction.id],
          }
        : { operation, tone: 'neutral', label: '—', grantIds: [] };
    }
    const broadest = allows.find((grant) => grant.scope === 'all' && !grant.hasDomain) ?? allows[0];
    const scope = broadest ? this.transloco.translate(`permissions.scope.${broadest.scope}`) : '';
    const suffix = broadest?.hasDomain ? ' *' : '';
    return {
      operation,
      tone: restriction ? 'warning' : 'success',
      label: `${scope}${suffix}`,
      grantIds: allows.map((grant) => grant.id),
    };
  }

  /** Gives or takes the operation from the subject's own grant on the model. */
  protected async toggle(subject: PermissionSubject, operation: string): Promise<void> {
    const grant = this.editableGrant(subject);
    await this.save(async () => {
      if (!grant) {
        await this.recordApi.create(PermissionMatrix.grantModel, {
          name: `${this.model()} · ${subject.name}`,
          model: this.model(),
          operations: operation,
          ...(subject.kind === 'role' ? { group_id: subject.id } : {}),
          ...(subject.kind === 'user' ? { user_id: subject.id } : {}),
        });
        return;
      }
      const operations = grant.operations.includes(operation)
        ? grant.operations.filter((name) => name !== operation)
        : [...grant.operations, operation];
      if (operations.length === 0) {
        await this.recordApi.unlink(PermissionMatrix.grantModel, [grant.id]);
      } else {
        await this.recordApi.write(PermissionMatrix.grantModel, [grant.id], { operations: operations.join(',') });
      }
    });
  }

  protected async changeScope(subject: PermissionSubject, scope: string): Promise<void> {
    const grant = this.editableGrant(subject);
    if (grant && grant.scope !== scope) {
      await this.save(() => this.recordApi.write(PermissionMatrix.grantModel, [grant.id], { scope }));
    }
  }

  /** Standard operations by their translated name, named ones by their own. */
  protected operationLabel(operation: string): string {
    const key = `permissions.operation.${operation}`;
    const label = this.transloco.translate(key);
    return label === key ? operation : label;
  }

  protected inputValue(event: Event): string {
    return event.target instanceof HTMLInputElement ? event.target.value : '';
  }

  protected openGrant(grantId: number): void {
    void this.router.navigateByUrl(this.crisolUrl.serialize(this.actionStack.withRecord(this.trail(), grantId)));
  }

  private async save(change: () => Promise<unknown>): Promise<void> {
    this.saving.set(true);
    try {
      await change();
      await this.queryClient.invalidateQueries({ queryKey: RecordApi.modelKey(PermissionMatrix.grantModel) });
      this.toastStore.show('success', this.transloco.translate('permissions.saved'));
    } catch (error) {
      this.toastStore.show('danger', this.errorDescriber.describe(error));
    } finally {
      this.saving.set(false);
    }
  }
}
