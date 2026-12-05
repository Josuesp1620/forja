import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { Button } from '../../../design/button/button';
import { FormContext } from '../formContext';

/** `<button type="object">`: saves the record if needed, then calls the method. */
@Component({
  selector: 'crisol-button-node',
  imports: [Button],
  template: `
    <button
      crisol-button
      type="button"
      [variant]="highlighted() ? 'primary' : 'soft'"
      [disabled]="form.busy()"
      (click)="run()"
    >
      {{ node().attrs['string'] ?? node().attrs['name'] }}
    </button>
  `,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ButtonNode {
  protected readonly form = inject(FormContext);
  readonly node = input.required<ArchElement>();
  protected readonly highlighted = computed(() => (this.node().attrs['class'] ?? '').includes('oe_highlight'));

  protected run(): void {
    const methodName = this.node().attrs['name'];
    if (this.node().attrs['type'] === 'object' && methodName) {
      void this.form.runObjectButton(methodName);
    }
  }
}
