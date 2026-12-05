import { ChangeDetectionStrategy, Component } from '@angular/core';

@Component({
  selector: 'crisol-menu-separator',
  template: '',
  host: { class: 'mx-2.5 my-1.5 block h-px bg-line', role: 'separator' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MenuSeparator {}
