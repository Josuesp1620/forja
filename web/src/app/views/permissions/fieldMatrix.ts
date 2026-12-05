import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { QueryClient, injectQuery } from '@tanstack/angular-query';
import { ErrorDescriber } from '../../core/api/errorDescriber';
import { ModelApi } from '../../core/api/modelApi';
import { RecordApi } from '../../core/api/recordApi';
import { Icon } from '../../design/icon/icon';
import { Select, type SelectOption } from '../../design/select/select';
import { Skeleton } from '../../design/skeleton/skeleton';
import { ToastStore } from '../../design/toast/toastStore';
import { toFieldAccessEntry, type FieldAccessEntry } from './fieldAccessEntry';
import type { PermissionSubject } from './permissionSubject';

/**
 * Fields × subjects of one model: each cell hides a field, makes it read-only or editable for everyone, a group or
 * a user. The user's own entry wins over their groups', which win over everyone's.
 */
@Component({
  selector: 'crisol-field-matrix',
  imports: [Icon, Select, Skeleton, TranslocoPipe],
  templateUrl: './fieldMatrix.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FieldMatrix {
  static readonly entryModel = 'crisol.field.access';

  private readonly recordApi = inject(RecordApi);
  private readonly modelApi = inject(ModelApi);
  private readonly queryClient = inject(QueryClient);
  private readonly transloco = inject(TranslocoService);
  private readonly toastStore = inject(ToastStore);
  private readonly errorDescriber = inject(ErrorDescriber);

  protected readonly model = signal('res.partner');
  protected readonly addedGroupIds = signal<number[]>([]);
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
  private readonly groupsQuery = injectQuery(() =>
    this.recordApi.searchReadQuery('res.groups', { domain: [], fields: ['name'], limit: 2000, offset: 0 }),
  );
  private readonly usersQuery = injectQuery(() =>
    this.recordApi.searchReadQuery('res.users', { domain: [], fields: ['name'], limit: 2000, offset: 0 }),
  );
  private readonly fieldsQuery = injectQuery(() => this.modelApi.fieldsQuery(this.model()));
  private readonly entriesQuery = injectQuery(() =>
    this.recordApi.searchReadQuery(FieldMatrix.entryModel, {
      domain: [['model', '=', this.model()]],
      fields: ['field', 'group_id', 'user_id', 'level'],
      limit: 2000,
      offset: 0,
    }),
  );

  protected readonly loading = computed(() => this.fieldsQuery.isPending() || this.entriesQuery.isPending());
  protected readonly modelOptions = computed<SelectOption[]>(() =>
    (this.modelsQuery.data()?.records ?? []).map((record) => ({
      value: String(record['model']),
      label: `${String(record['name'])} (${String(record['model'])})`,
    })),
  );
  protected readonly levelOptions = computed<SelectOption[]>(() =>
    ['hidden', 'readonly', 'editable'].map((level) => ({
      value: level,
      label: this.transloco.translate(`permissions.level.${level}`),
    })),
  );
  private readonly groupNames = computed(
    () => new Map((this.groupsQuery.data()?.records ?? []).map((record) => [record.id, String(record['name'])])),
  );
  private readonly entries = computed(() => (this.entriesQuery.data()?.records ?? []).map(toFieldAccessEntry));
  protected readonly fields = computed(() =>
    Object.entries(this.fieldsQuery.data() ?? {})
      .flatMap(([name, field]) => (field ? [{ name, label: field.string }] : []))
      .sort((left, right) => left.label.localeCompare(right.label)),
  );
  protected readonly groupOptions = computed<SelectOption[]>(() =>
    [...this.groupNames()]
      .filter(([id]) => !this.subjects().some((subject) => subject.kind === 'group' && subject.id === id))
      .map(([id, name]) => ({ value: String(id), label: name })),
  );

  protected readonly subjects = computed<PermissionSubject[]>(() => {
    const userNames = new Map(
      (this.usersQuery.data()?.records ?? []).map((record) => [record.id, String(record['name'])]),
    );
    const groupIds = [
      ...new Set([
        ...this.entries().flatMap((entry) => (entry.groupId === null ? [] : [entry.groupId])),
        ...this.addedGroupIds(),
      ]),
    ];
    const userIds = [...new Set(this.entries().flatMap((entry) => (entry.userId === null ? [] : [entry.userId])))];
    return [
      { key: 'everyone', kind: 'everyone', id: null, name: this.transloco.translate('permissions.everyone') },
      ...groupIds.map((id): PermissionSubject => ({
        key: `group:${id}`,
        kind: 'group',
        id,
        name: this.groupNames().get(id) ?? `#${id}`,
      })),
      ...userIds.map((id): PermissionSubject => ({
        key: `user:${id}`,
        kind: 'user',
        id,
        name: userNames.get(id) ?? `#${id}`,
      })),
    ];
  });

  protected entry(subject: PermissionSubject, field: string): FieldAccessEntry | null {
    return (
      this.entries().find(
        (entry) =>
          entry.field === field &&
          (subject.kind === 'everyone'
            ? entry.groupId === null && entry.userId === null
            : subject.kind === 'group'
              ? entry.groupId === subject.id
              : entry.userId === subject.id),
      ) ?? null
    );
  }

  protected addGroup(groupId: string): void {
    const id = Number(groupId);
    if (Number.isInteger(id) && id > 0) {
      this.addedGroupIds.update((ids) => [...ids, id]);
    }
  }

  /** Sets, changes or (with an empty level) removes the entry of a subject on a field. */
  protected async setLevel(subject: PermissionSubject, field: string, level: string): Promise<void> {
    const current = this.entry(subject, field);
    this.saving.set(true);
    try {
      if (current && level === '') {
        await this.recordApi.unlink(FieldMatrix.entryModel, [current.id]);
      } else if (current) {
        await this.recordApi.write(FieldMatrix.entryModel, [current.id], { level });
      } else if (level !== '') {
        await this.recordApi.create(FieldMatrix.entryModel, {
          model: this.model(),
          field,
          level,
          ...(subject.kind === 'group' ? { group_id: subject.id } : {}),
          ...(subject.kind === 'user' ? { user_id: subject.id } : {}),
        });
      }
      await this.queryClient.invalidateQueries({ queryKey: RecordApi.modelKey(FieldMatrix.entryModel) });
      this.toastStore.show('success', this.transloco.translate('permissions.saved'));
    } catch (error) {
      this.toastStore.show('danger', this.errorDescriber.describe(error));
    } finally {
      this.saving.set(false);
    }
  }
}
