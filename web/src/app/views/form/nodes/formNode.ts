import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { evaluateModifier } from '../../../core/expressions/expressionEvaluator';
import { childElements, textContent } from '../../shared/archQueries';
import { FormContext } from '../formContext';
import type { WidgetDisplay } from '../widgets/fieldWidget';
import { ButtonNode } from './buttonNode';
import { FieldNode } from './fieldNode';
import { GroupNode } from './groupNode';
import { NotebookNode } from './notebookNode';
import { TitleNode } from './titleNode';

/**
 * Renders one node of a form arch and recurses into its children. Group and notebook receive the child template
 * instead of importing this component, which keeps the recursion in one place.
 */
@Component({
  selector: 'crisol-form-node',
  imports: [ButtonNode, FieldNode, GroupNode, NotebookNode, TitleNode],
  template: `
    @if (!invisible()) {
      @switch (node().tag) {
        @case ('field') {
          <crisol-field-node [node]="node()" [display]="display()" />
        }
        @case ('group') {
          <crisol-group-node [node]="node()" [childTemplate]="childTemplate" />
        }
        @case ('notebook') {
          <crisol-notebook-node [node]="node()" [childTemplate]="childTemplate" />
        }
        @case ('h1') {
          <crisol-title-node [node]="node()" />
        }
        @case ('separator') {
          <h3 class="mt-5 mb-1 border-b border-line pb-1 text-sm font-semibold text-muted">
            {{ node().attrs['string'] }}
          </h3>
        }
        @case ('label') {
          <span class="text-muted">{{ node().attrs['string'] ?? text() }}</span>
        }
        @case ('button') {
          <crisol-button-node [node]="node()" />
        }
        @case ('newline') {}
        @default {
          @for (child of children(); track $index) {
            <crisol-form-node [node]="child" [display]="display()" />
          }
        }
      }
    }

    <ng-template #childTemplate let-element let-display="display">
      <crisol-form-node [node]="element" [display]="display" />
    </ng-template>
  `,
  host: { '[class]': "node().tag === 'field' || node().tag === 'group' ? 'contents' : 'block'" },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FormNode {
  private readonly form = inject(FormContext);
  readonly node = input.required<ArchElement>();
  readonly display = input<WidgetDisplay>('block');

  protected readonly invisible = computed(() =>
    evaluateModifier(this.node().attrs['invisible'], this.form.state.values()),
  );
  /** The button box renders in the control panel, not in the sheet. */
  protected readonly children = computed(() =>
    childElements(this.node()).filter((child) => child.attrs['name'] !== 'button_box'),
  );
  protected readonly text = computed(() => textContent(this.node()));
}
