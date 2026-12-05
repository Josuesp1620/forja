import { ChangeDetectionStrategy, Component } from '@angular/core';
import { Checkbox } from '../../../design/checkbox/checkbox';
import { FieldWidget } from './fieldWidget';

@Component({
  selector: 'crisol-boolean-widget',
  imports: [Checkbox],
  template: `
    <crisol-checkbox
      [inputId]="inputId()"
      [checked]="value() === true"
      [disabled]="readonly()"
      (checkedChange)="setValue($event)"
    />
  `,
  host: { class: 'flex h-7.5 items-center' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BooleanWidget extends FieldWidget {}
