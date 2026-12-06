import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { isRecordObject } from '../../../core/api/narrow';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { evaluateExpression } from '../../../core/expressions/expressionEvaluator';
import { Button } from '../../../design/button/button';
import { FormContext } from '../formContext';

/**
 * `<button type="object">`: saves the record if needed, then calls the method with its `context` (Odoo's
 * `context="{'password': password}"`) as arguments.
 */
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
  protected readonly highlighted = computed(() => {
    const classes = this.node().attrs['class'] ?? '';
    return classes.includes('oe_highlight') || classes.includes('btn-primary');
  });

  protected run(): void {
    const methodName = this.node().attrs['name'];
    if (this.node().attrs['type'] === 'object' && methodName) {
      const context = evaluateExpression(this.node().attrs['context'], this.form.state.values());
      void this.form.runObjectButton(methodName, isRecordObject(context) ? context : {});
    }
  }
}
