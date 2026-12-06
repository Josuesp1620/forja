import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { evaluateModifier } from '../../../core/expressions/expressionEvaluator';
import { Avatar } from '../../../design/avatar/avatar';
import { fieldElements } from '../../shared/archQueries';
import { FormContext } from '../formContext';
import { FieldNode } from './fieldNode';

/** `<h1>` of the sheet: the record portrait (unless the form shows its image) next to the name in large type. */
@Component({
  selector: 'crisol-title-node',
  imports: [Avatar, FieldNode],
  template: `
    @if (!hasAvatarField()) {
      @if (portraitName(); as name) {
        <crisol-avatar class="max-md:hidden" size="portraitLarge" [name]="name" />
        <crisol-avatar class="md:hidden" size="portraitMedium" [name]="name" />
      } @else {
        <span class="size-14 rounded-3xl bg-sunken md:size-22" aria-hidden="true"></span>
      }
    }
    <h1 class="min-w-0 self-center">
      @for (element of fields(); track $index) {
        <crisol-field-node [node]="element" display="title" />
      }
    </h1>
  `,
  host: {
    '[class]':
      "hasAvatarField() ? 'mb-5 grid' : 'mb-5 grid grid-cols-[56px_minmax(0,1fr)] gap-3 md:grid-cols-[88px_minmax(0,1fr)] md:gap-4.5'",
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TitleNode {
  private readonly form = inject(FormContext);
  readonly node = input.required<ArchElement>();

  /** The title's fields that their `invisible` leaves shown (Odoo's two name fields, company and person). */
  protected readonly fields = computed(() =>
    fieldElements(this.node()).filter(
      (element) => !evaluateModifier(element.attrs['invisible'], this.form.state.values()),
    ),
  );
  /** The form shows the record's own image (`class="oe_avatar"`), so no initials portrait. */
  protected readonly hasAvatarField = computed(() => {
    const arch = this.form.arch();
    return arch !== null && fieldElements(arch).some((element) => (element.attrs['class'] ?? '').includes('oe_avatar'));
  });
  protected readonly portraitName = computed(() => {
    const name = this.form.state.values()['name'];
    return typeof name === 'string' && name.trim() !== '' ? name : null;
  });
}
