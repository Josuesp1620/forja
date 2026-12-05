import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { ContentUrls } from '../../core/api/contentUrls';
import type { ServerRecord } from '../../core/api/types/recordValues';
import { FieldFormatter } from '../../core/format/fieldFormatter';
import { Avatar } from '../../design/avatar/avatar';
import { Badge } from '../../design/badge/badge';
import type { ListColumn } from './listColumn';

/**
 * One cell: the record name (or the column carrying the arch's image) gets its avatar, selections show as badges,
 * the rest as formatted text.
 */
@Component({
  selector: 'td[crisol-list-cell]',
  imports: [Avatar, Badge],
  template: `
    @if ((column().name === 'name' || column().imageField) && text()) {
      <span class="flex items-center gap-2.5 font-medium">
        <crisol-avatar size="initial" [name]="text()" [src]="imageUrl()" />
        <span class="truncate">{{ text() }}</span>
      </span>
    } @else if (column().field.type === 'selection' && text()) {
      <crisol-badge>{{ text() }}</crisol-badge>
    } @else {
      {{ text() }}
    }
  `,
  host: {
    class: 'h-10 max-w-70 truncate border-b border-line px-3 whitespace-nowrap',
    '[class.text-right]': 'column().numeric',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ListCell {
  private readonly formatter = inject(FieldFormatter);
  private readonly contentUrls = inject(ContentUrls);
  readonly column = input.required<ListColumn>();
  readonly record = input.required<ServerRecord>();
  protected readonly text = computed(() =>
    this.formatter.format(this.record()[this.column().name], this.column().field),
  );
  protected readonly imageUrl = computed(() =>
    this.contentUrls.recordImage(this.column().model, this.record(), this.column().imageField),
  );
}
