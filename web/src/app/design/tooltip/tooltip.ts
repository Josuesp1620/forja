import { Directive, input } from '@angular/core';

/**
 * Short hint on hover and focus. It reuses the native `title` tooltip and mirrors it to `aria-description`, which
 * is enough for the few disabled "coming soon" controls that need one.
 */
@Directive({
  selector: '[crisolTooltip]',
  host: {
    '[attr.title]': 'crisolTooltip()',
    '[attr.aria-description]': 'crisolTooltip()',
  },
})
export class Tooltip {
  readonly crisolTooltip = input.required<string>();
}
