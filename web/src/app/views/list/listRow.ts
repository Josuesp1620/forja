import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import type { ServerRecord } from '../../core/api/types/recordValues';
import { Checkbox } from '../../design/checkbox/checkbox';
import type { ListColumn } from './listColumn';
import { ListCell } from './listCell';

@Component({
  selector: 'tr[crisol-list-row]',
  imports: [Checkbox, ListCell],
  template: `
    <td class="h-10 w-11 border-b border-line pl-3.5" (click)="$event.stopPropagation()">
      <crisol-checkbox [checked]="selected()" [label]="recordName()" (checkedChange)="toggled.emit($event)" />
    </td>
    @for (column of columns(); track column.name) {
      <td crisol-list-cell [column]="column" [record]="record()"></td>
    }
    <td class="border-b border-line"></td>
  `,
  host: {
    class: 'cursor-pointer hover:bg-canvas',
    '[class.bg-accent-soft]': 'selected()',
    '(click)': 'opened.emit()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ListRow {
  readonly record = input.required<ServerRecord>();
  readonly columns = input.required<ListColumn[]>();
  readonly selected = input(false);
  readonly toggled = output<boolean>();
  readonly opened = output();

  protected readonly recordName = computed(() => {
    const name = this.record()['name'];
    return typeof name === 'string' ? name : null;
  });
}
