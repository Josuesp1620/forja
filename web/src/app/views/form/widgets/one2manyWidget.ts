import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { QueryClient, injectQuery } from '@tanstack/angular-query';
import { ErrorDescriber } from '../../../core/api/errorDescriber';
import { ModelApi } from '../../../core/api/modelApi';
import { RecordApi } from '../../../core/api/recordApi';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { isIconName, type IconName } from '../../../design/icon/iconSet';
import { IconButton } from '../../../design/iconButton/iconButton';
import { Skeleton } from '../../../design/skeleton/skeleton';
import { ToastStore } from '../../../design/toast/toastStore';
import { ActionRunner } from '../../dialogs/actionRunner';
import { childElements } from '../../shared/archQueries';
import { buildListColumns } from '../../list/listColumn';
import { ListCell } from '../../list/listCell';
import { FieldWidget } from './fieldWidget';

/**
 * Read-only lines of a one2many, with the columns of the related model's list view and its object buttons on each
 * line (the trash of an API key), whose answered action is followed.
 */
@Component({
  selector: 'crisol-one2many-widget',
  imports: [IconButton, ListCell, Skeleton, TranslocoPipe],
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
              @if (buttons().length > 0) {
                <th class="h-9.5 border-b border-line"></th>
              }
            </tr>
          </thead>
          <tbody>
            @for (record of lines.data() ?? []; track record.id) {
              <tr>
                @for (column of columns(); track column.name) {
                  <td crisol-list-cell [column]="column" [record]="record"></td>
                }
                @if (buttons().length > 0) {
                  <td class="border-b border-line px-1 text-right whitespace-nowrap">
                    @for (button of buttons(); track $index) {
                      <button
                        crisol-icon-button
                        type="button"
                        variant="ghost"
                        [icon]="buttonIcon(button)"
                        [label]="button.attrs['string'] ?? button.attrs['name'] ?? ''"
                        [disabled]="busy()"
                        (click)="press(button, record.id)"
                      ></button>
                    }
                  </td>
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
  protected readonly buttons = computed(() => {
    const arch = this.relationList.data()?.arch;
    return arch
      ? childElements(arch).filter((element) => element.tag === 'button' && element.attrs['type'] === 'object')
      : [];
  });
  protected readonly busy = signal(false);
  private readonly actionRunner = inject(ActionRunner);
  private readonly queryClient = inject(QueryClient);
  private readonly toastStore = inject(ToastStore);
  private readonly errorDescriber = inject(ErrorDescriber);

  protected buttonIcon(button: ArchElement): IconName {
    const icon = button.attrs['icon'] ?? '';
    return isIconName(icon) ? icon : 'arrowRight';
  }

  protected async press(button: ArchElement, recordId: number): Promise<void> {
    const methodName = button.attrs['name'];
    if (!methodName) {
      return;
    }
    this.busy.set(true);
    try {
      const result = await this.recordApi.call(this.relation(), methodName, [recordId]);
      await this.actionRunner.run(result);
      await this.queryClient.invalidateQueries({ queryKey: RecordApi.modelKey(this.relation()) });
      await this.queryClient.invalidateQueries({ queryKey: RecordApi.modelKey(this.form.model()) });
    } catch (error) {
      this.toastStore.show('danger', this.errorDescriber.describe(error));
    } finally {
      this.busy.set(false);
    }
  }

  protected readonly lines = injectQuery(() => ({
    ...this.recordApi.readQuery(
      this.relation(),
      this.ids(),
      this.columns().map((column) => column.name),
    ),
    enabled: this.ids().length > 0 && this.columns().length > 0,
  }));
}
