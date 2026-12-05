import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, type TemplateRef } from '@angular/core';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { childElements } from '../../shared/archQueries';

/** `<group>`: nested groups become columns; fields inside get a label column. */
@Component({
  selector: 'crisol-group-node',
  imports: [NgTemplateOutlet],
  template: `
    <div [class]="hasColumns() ? 'grid gap-x-9 md:grid-cols-2' : 'flex flex-col'">
      @if (node().attrs['string']; as title) {
        <h3 class="pt-3 pb-1 text-sm font-semibold text-muted md:col-span-2">{{ title }}</h3>
      }
      @for (child of children(); track $index) {
        <ng-container
          *ngTemplateOutlet="childTemplate(); context: { $implicit: child, display: hasColumns() ? 'block' : 'row' }"
        />
      }
    </div>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class GroupNode {
  readonly node = input.required<ArchElement>();
  readonly childTemplate = input.required<TemplateRef<unknown>>();

  protected readonly children = computed(() => childElements(this.node()));
  protected readonly hasColumns = computed(() => this.children().some((child) => child.tag === 'group'));
}
