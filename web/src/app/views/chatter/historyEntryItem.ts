import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import type { HistoryEntry } from '../../core/api/types/historyEntry';
import { LocaleStore } from '../../core/i18n/localeStore';
import { Avatar } from '../../design/avatar/avatar';

/** One audit entry: who, when, and each tracked change as old → new. */
@Component({
  selector: 'crisol-history-entry-item',
  imports: [Avatar, TranslocoPipe],
  template: `
    <crisol-avatar size="entry" [name]="userName()" />
    <div class="min-w-0">
      <p>
        <b class="font-semibold">{{ userName() }}</b>
        <time class="ml-1.5 text-xs text-subtle" [attr.datetime]="entry().date">{{ time() }}</time>
      </p>
      @for (change of entry().changes; track change.field) {
        <p class="text-muted">
          <s class="text-subtle">{{ change.old || '—' }}</s>
          → {{ change.new || '—' }}
          <span class="text-subtle">({{ change.label }})</span>
        </p>
      } @empty {
        <p>{{ summaryKey() | transloco: { method: entry().method || '' } }}</p>
      }
    </div>
  `,
  host: { class: 'grid grid-cols-[32px_minmax(0,1fr)] gap-2.5 py-2' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class HistoryEntryItem {
  private readonly localeStore = inject(LocaleStore);
  readonly entry = input.required<HistoryEntry>();

  protected readonly userName = computed(() => {
    const user = this.entry().user;
    return user ? user[1] : '—';
  });
  protected readonly time = computed(() =>
    new Date(this.entry().date).toLocaleTimeString(this.localeStore.localeTag(), {
      hour: '2-digit',
      minute: '2-digit',
    }),
  );
  protected readonly summaryKey = computed(() => {
    switch (this.entry().operation) {
      case 'create':
        return 'chatter.created';
      case 'unlink':
        return 'chatter.deleted';
      case 'write':
        return 'chatter.updated';
      default:
        return 'chatter.called';
    }
  });
}
