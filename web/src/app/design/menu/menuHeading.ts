import { ChangeDetectionStrategy, Component } from '@angular/core';

@Component({
  selector: 'crisol-menu-heading',
  template: `<ng-content />`,
  host: { class: 'block px-2.5 pt-2 pb-1 text-xs font-semibold text-subtle', role: 'presentation' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MenuHeading {}
