import { Directive, input } from '@angular/core';

/**
 * Short hint on hover and focus. It reuses the native `title` tooltip and mirrors it to `aria-description`, which
 * is enough for the few disabled "coming soon" controls that need one.
 */
@Directive({
  selector: '[fjTooltip]',
  host: {
    '[attr.title]': 'fjTooltip()',
    '[attr.aria-description]': 'fjTooltip()',
  },
})
export class Tooltip {
  readonly fjTooltip = input.required<string>();
}
