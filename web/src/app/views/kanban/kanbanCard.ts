import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { ContentUrls } from '../../core/api/contentUrls';
import type { FieldDescription } from '../../core/api/types/fieldDescription';
import type { ServerRecord } from '../../core/api/types/recordValues';
import { FieldFormatter } from '../../core/format/fieldFormatter';
import { initials, stableColor } from '../../core/format/stableColor';
import { Badge } from '../../design/badge/badge';
import { Icon } from '../../design/icon/icon';
import type { IconName } from '../../design/icon/iconSet';

export interface CardField {
  name: string;
  field: FieldDescription;
}

/** Kanban card as in the mockups: portrait column, name, contact lines with icons and badges. */
@Component({
  selector: 'crisol-kanban-card',
  imports: [Badge, Icon],
  template: `
    <button type="button" class="flex h-full min-h-28 w-full items-stretch text-left" (click)="opened.emit()">
      @if (imageUrl(); as url) {
        <span class="w-19 shrink-0 bg-sunken" aria-hidden="true">
          <img class="size-full object-cover" alt="" loading="lazy" [src]="url" />
        </span>
      } @else {
        <span
          class="flex w-19 shrink-0 items-center justify-center text-3xl font-semibold text-on-accent"
          [style.background-color]="portraitColor()"
          aria-hidden="true"
        >
          {{ portraitLetter() }}
        </span>
      }
      <span class="flex min-w-0 flex-1 flex-col gap-0.75 px-3 py-2.5">
        <b class="truncate font-semibold">{{ title() }}</b>
        @for (line of lines(); track line.name) {
          <span class="flex min-w-0 items-center gap-1.5 text-sm text-muted">
            @if (line.icon; as icon) {
              <crisol-icon [name]="icon" [size]="14" />
            }
            <span class="truncate">{{ line.text }}</span>
          </span>
        }
        @if (badges().length > 0) {
          <span class="mt-auto flex flex-wrap items-center gap-1.5 pt-1">
            @for (badge of badges(); track $index) {
              <crisol-badge>{{ badge }}</crisol-badge>
            }
          </span>
        }
      </span>
    </button>
  `,
  host: {
    class: 'block overflow-hidden rounded-xl border border-line bg-surface transition-shadow hover:shadow-float',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class KanbanCard {
  private static readonly lineIcons: Record<string, IconName | undefined> = {
    city: 'mapPin',
    email: 'mail',
    phone: 'phone',
    mobile: 'phone',
  };

  private readonly formatter = inject(FieldFormatter);
  private readonly contentUrls = inject(ContentUrls);
  readonly model = input.required<string>();
  readonly record = input.required<ServerRecord>();
  readonly fields = input.required<CardField[]>();
  readonly opened = output();

  private readonly texts = computed(() =>
    this.fields().map((cardField) => ({
      ...cardField,
      text: this.formatter.format(this.record()[cardField.name], cardField.field),
    })),
  );
  protected readonly title = computed(
    () => this.texts().find((entry) => entry.name === 'name')?.text || this.texts()[0]?.text || `#${this.record().id}`,
  );
  /** The card's portrait: the first image field of the arch (its 128 px copy, cached by checksum). */
  protected readonly imageUrl = computed(() =>
    this.contentUrls.recordImage(
      this.model(),
      this.record(),
      this.fields().find((cardField) => cardField.field.type === 'image')?.name ?? null,
    ),
  );
  protected readonly portraitColor = computed(() => stableColor(this.title()));
  protected readonly portraitLetter = computed(() => initials(this.title(), 1));
  protected readonly lines = computed(() =>
    this.texts()
      .filter((entry) => entry.name !== 'name' && entry.text !== '' && !KanbanCard.isBadgeType(entry.field))
      .map((entry) => ({ name: entry.name, text: entry.text, icon: KanbanCard.lineIcons[entry.name] ?? null })),
  );
  protected readonly badges = computed(() =>
    this.texts()
      .filter((entry) => KanbanCard.isBadgeType(entry.field) && entry.text !== '')
      .map((entry) => entry.text),
  );

  private static isBadgeType(field: FieldDescription): boolean {
    return field.type === 'selection';
  }
}
