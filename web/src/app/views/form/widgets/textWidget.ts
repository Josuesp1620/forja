import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { Input } from '../../../design/input/input';
import { FieldWidget } from './fieldWidget';

@Component({
  selector: 'fj-text-widget',
  imports: [Input],
  template: `
    <textarea
      fjInput
      appearance="inline"
      rows="3"
      class="h-auto! py-1"
      [id]="inputId()"
      [value]="text()"
      [placeholder]="placeholder()"
      [readOnly]="readonly()"
      [invalid]="invalid()"
      [dirty]="changed()"
      (input)="setValue(inputValue($event))"
    ></textarea>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TextWidget extends FieldWidget {
  protected readonly text = computed(() => {
    const value = this.value();
    return typeof value === 'string' ? value : '';
  });
}
