import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { Router } from '@angular/router';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { QueryClient, injectQuery } from '@tanstack/angular-query';
import { ErrorDescriber } from '../../core/api/errorDescriber';
import { PermissionApi } from '../../core/api/permissionApi';
import { RecordApi } from '../../core/api/recordApi';
import type { AccessExplanation } from '../../core/api/types/accessExplanation';
import type { PermissionSummary } from '../../core/api/types/permissionSummary';
import { SimulationStore } from '../../core/session/simulationStore';
import { Badge } from '../../design/badge/badge';
import { Button } from '../../design/button/button';
import { Input } from '../../design/input/input';
import { Select, type SelectOption } from '../../design/select/select';
import { ExplanationPanel } from './explanationPanel';

/**
 * "Why can or can't this user do this?": pick a user, a model, an operation and optionally a record; the server
 * answers with the exact grants. From here an administrator also sees what a user may do on every model, or the
 * whole application as that user.
 */
@Component({
  selector: 'crisol-access-explain',
  imports: [Badge, Button, ExplanationPanel, Input, Select, TranslocoPipe],
  templateUrl: './accessExplain.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AccessExplain {
  private readonly recordApi = inject(RecordApi);
  private readonly permissionApi = inject(PermissionApi);
  private readonly errorDescriber = inject(ErrorDescriber);
  private readonly simulation = inject(SimulationStore);
  private readonly queryClient = inject(QueryClient);
  private readonly router = inject(Router);
  private readonly transloco = inject(TranslocoService);

  protected readonly userId = signal('');
  protected readonly model = signal('res.partner');
  protected readonly operation = signal('read');
  protected readonly recordId = signal('');
  protected readonly explanation = signal<AccessExplanation | null>(null);
  protected readonly summary = signal<PermissionSummary | null>(null);
  protected readonly error = signal<string | null>(null);
  protected readonly busy = signal(false);

  private readonly usersQuery = injectQuery(() =>
    this.recordApi.searchReadQuery('res.users', { domain: [], fields: ['name', 'login'], limit: 2000, offset: 0 }),
  );
  private readonly groupsQuery = injectQuery(() =>
    this.recordApi.searchReadQuery('res.groups', { domain: [], fields: ['name'], limit: 2000, offset: 0 }),
  );
  private readonly modelsQuery = injectQuery(() =>
    this.recordApi.searchReadQuery('ir.model', {
      domain: [],
      fields: ['model', 'name'],
      order: 'model',
      limit: 2000,
      offset: 0,
    }),
  );
  private readonly operationsQuery = injectQuery(() => this.permissionApi.operationsQuery(this.model()));

  protected readonly userNames = computed(
    () => new Map((this.usersQuery.data()?.records ?? []).map((record) => [record.id, String(record['name'])])),
  );
  protected readonly groupNames = computed(
    () => new Map((this.groupsQuery.data()?.records ?? []).map((record) => [record.id, String(record['name'])])),
  );
  protected readonly userOptions = computed<SelectOption[]>(() =>
    (this.usersQuery.data()?.records ?? []).map((record) => ({
      value: String(record.id),
      label: `${String(record['name'])} (${String(record['login'])})`,
    })),
  );
  protected readonly modelOptions = computed<SelectOption[]>(() =>
    (this.modelsQuery.data()?.records ?? []).map((record) => ({
      value: String(record['model']),
      label: `${String(record['name'])} (${String(record['model'])})`,
    })),
  );
  protected readonly operationOptions = computed<SelectOption[]>(() =>
    (this.operationsQuery.data() ?? []).map((operation) => {
      const key = `permissions.operation.${operation.name}`;
      const translated = this.transloco.translate(key);
      const name = translated === key ? operation.name : translated;
      return { value: operation.name, label: operation.description ? `${name} · ${operation.description}` : name };
    }),
  );
  private readonly selectedUser = computed(() => {
    const id = Number(this.userId());
    return Number.isInteger(id) && id > 0 ? id : null;
  });

  protected inputValue(event: Event): string {
    return event.target instanceof HTMLInputElement ? event.target.value : '';
  }

  protected async explain(): Promise<void> {
    const userId = this.selectedUser();
    if (userId === null) {
      return;
    }
    const recordId = Number(this.recordId());
    await this.run(async () => {
      const explanation = await this.permissionApi.explain({
        user_id: userId,
        model: this.model(),
        operation: this.operation(),
        ...(Number.isInteger(recordId) && recordId > 0 ? { record_id: recordId } : {}),
      });
      this.explanation.set(explanation);
    });
  }

  protected async summarize(): Promise<void> {
    const userId = this.selectedUser();
    if (userId !== null) {
      await this.run(async () => {
        const summary = await this.permissionApi.simulate(userId, []);
        this.summary.set(summary);
      });
    }
  }

  /** Shows the whole application as the user until the banner's exit. */
  protected async seeAs(): Promise<void> {
    const userId = this.selectedUser();
    if (userId === null) {
      return;
    }
    this.simulation.start({ id: userId, name: this.userNames().get(userId) ?? `#${userId}` });
    this.queryClient.clear();
    await this.router.navigateByUrl('/crisol');
  }

  private async run(work: () => Promise<void>): Promise<void> {
    this.busy.set(true);
    this.error.set(null);
    try {
      await work();
    } catch (error) {
      this.error.set(this.errorDescriber.describe(error));
    } finally {
      this.busy.set(false);
    }
  }
}
