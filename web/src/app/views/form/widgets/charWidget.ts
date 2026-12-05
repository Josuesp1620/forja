import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { Input } from '../../../design/input/input';
import { FieldWidget } from './fieldWidget';

@Component({
  selector: 'fj-char-widget',
  imports: [Input],
  template: `
    <input
      fjInput
      type="text"
      [appearance]="display() === 'title' ? 'title' : 'inline'"
      [id]="inputId()"
      [value]="text()"
      [placeholder]="placeholder()"
      [readOnly]="readonly()"
      [invalid]="invalid()"
      [dirty]="changed()"
      [attr.aria-required]="field().required || null"
      (input)="setValue(inputValue($event))"
    />
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CharWidget extends FieldWidget {
  protected readonly text = computed(() => {
    const value = this.value();
    return typeof value === 'string' ? value : '';
  });
}
