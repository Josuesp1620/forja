import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ModelApi } from '../../../core/api/modelApi';
import { RecordApi } from '../../../core/api/recordApi';
import { Skeleton } from '../../../design/skeleton/skeleton';
import { buildListColumns } from '../../list/listColumn';
import { ListCell } from '../../list/listCell';
import { FieldWidget } from './fieldWidget';

/** Read-only lines of a one2many, with the columns of the related model's list view. */
@Component({
  selector: 'crisol-one2many-widget',
  imports: [ListCell, Skeleton, TranslocoPipe],
  template: `
    @if (lines.isPending() && ids().length > 0) {
      <crisol-skeleton class="my-3 h-4 w-1/2" />
    } @else if (ids().length === 0) {
      <p class="px-3 py-4 text-muted">{{ 'values.none' | transloco }}</p>
    } @else {
      <div class="overflow-x-auto">
        <table class="w-full border-collapse">
          <thead>
            <tr>
              @for (column of columns(); track column.name) {
                <th
                  class="h-9.5 border-b border-line px-3 text-sm font-semibold whitespace-nowrap text-muted"
                  [class.text-right]="column.numeric"
                  [class.text-left]="!column.numeric"
                >
                  {{ column.label }}
                </th>
              }
            </tr>
          </thead>
          <tbody>
            @for (record of lines.data() ?? []; track record.id) {
              <tr>
                @for (column of columns(); track column.name) {
                  <td crisol-list-cell [column]="column" [record]="record"></td>
                }
              </tr>
            }
          </tbody>
        </table>
      </div>
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class One2manyWidget extends FieldWidget {
  private readonly modelApi = inject(ModelApi);
  private readonly recordApi = inject(RecordApi);
  private readonly relation = computed(() => this.field().relation ?? '');

  protected readonly ids = computed(() => {
    const value = this.value();
    const items: unknown[] = Array.isArray(value) ? value : [];
    return items.filter((item): item is number => typeof item === 'number');
  });
  private readonly relationFields = injectQuery(() => ({
    ...this.modelApi.fieldsQuery(this.relation()),
    enabled: this.relation() !== '',
  }));
  private readonly relationList = injectQuery(() => ({
    ...this.modelApi.viewQuery(this.relation(), 'list'),
    enabled: this.relation() !== '',
  }));
  protected readonly columns = computed(() => {
    const arch = this.relationList.data()?.arch;
    const fields = this.relationFields.data();
    return arch && fields
      ? buildListColumns(arch, fields, this.relation()).filter((column) => column.optional !== 'hide')
      : [];
  });
  protected readonly lines = injectQuery(() => ({
    ...this.recordApi.readQuery(
      this.relation(),
      this.ids(),
      this.columns().map((column) => column.name),
    ),
    enabled: this.ids().length > 0 && this.columns().length > 0,
  }));
}
