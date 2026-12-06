import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, type TemplateRef } from '@angular/core';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { childElements } from '../../shared/archQueries';
import { AddressNode } from './addressNode';

/** One entry of a group: a node, or an address label with its address block (one row). */
type GroupEntry = { element: ArchElement; address: null } | { element: ArchElement; address: ArchElement };

/** `<group>`: nested groups become columns; fields inside get a label column. */
@Component({
  selector: 'crisol-group-node',
  imports: [AddressNode, NgTemplateOutlet],
  template: `
    <div [class]="hasColumns() ? 'grid gap-x-9 md:grid-cols-2' : 'flex flex-col'">
      @if (node().attrs['string']; as title) {
        <h3 class="pt-3 pb-1 text-sm font-semibold text-muted md:col-span-2">{{ title }}</h3>
      }
      @for (entry of entries(); track $index) {
        @if (entry.address; as address) {
          <crisol-address-node [labelNode]="entry.element" [node]="address" />
        } @else {
          <ng-container
            *ngTemplateOutlet="
              childTemplate();
              context: { $implicit: entry.element, display: hasColumns() ? 'block' : 'row' }
            "
          />
        }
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
  /** Odoo's address label (`o_td_label`) and the address block after it share one row. */
  protected readonly entries = computed(() => {
    const entries: GroupEntry[] = [];
    const children = this.children();
    for (let position = 0; position < children.length; position++) {
      const element = children[position];
      const next = children[position + 1];
      if (element && AddressNode.isLabel(element) && next && AddressNode.isAddress(next)) {
        entries.push({ element, address: next });
        position++;
      } else if (element) {
        entries.push({ element, address: null });
      }
    }
    return entries;
  });
}
