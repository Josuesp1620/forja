import { ChangeDetectionStrategy, Component, computed, input, numberAttribute, viewChild } from '@angular/core';
import { FormView } from '../../views/form/formView';
import type { LeaveConfirmation } from '../../views/form/unsavedChangesGuard';

/** `/app/:menuId/action/:actionId/:recordId`, where `recordId` is a number or `new`. */
@Component({
  selector: 'crisol-record-page',
  imports: [FormView],
  template: `<crisol-form-view [menuId]="menuId()" [actionId]="actionId()" [recordId]="recordNumber()" />`,
  host: { class: 'flex min-h-0 flex-1 flex-col' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class RecordPage implements LeaveConfirmation {
  readonly menuId = input.required({ transform: numberAttribute });
  readonly actionId = input.required({ transform: numberAttribute });
  readonly recordId = input.required<string>();

  private readonly formView = viewChild(FormView);
  protected readonly recordNumber = computed(() => {
    const recordId = Number(this.recordId());
    return Number.isInteger(recordId) && recordId > 0 ? recordId : null;
  });

  canLeave(): Promise<boolean> {
    return this.formView()?.canLeave() ?? Promise.resolve(true);
  }
}
