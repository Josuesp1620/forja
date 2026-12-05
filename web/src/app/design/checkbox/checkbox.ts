import { ChangeDetectionStrategy, Component, input, model } from '@angular/core';
import { Icon } from '../icon/icon';

@Component({
  selector: 'fj-checkbox',
  imports: [Icon],
  template: `
    <input
      type="checkbox"
      class="peer size-4 cursor-pointer appearance-none rounded-xs border-[1.5px] border-line-strong bg-surface
        checked:border-accent checked:bg-accent indeterminate:border-accent indeterminate:bg-accent
        disabled:cursor-not-allowed disabled:opacity-50"
      [id]="inputId()"
      [checked]="checked()"
      [indeterminate]="indeterminate()"
      [disabled]="disabled()"
      [attr.aria-label]="label()"
      (click)="$event.stopPropagation()"
      (change)="toggle($event)"
    />
    <fj-icon
      name="check"
      [size]="12"
      class="pointer-events-none absolute hidden text-on-accent peer-checked:inline-flex"
    />
    <fj-icon
      name="minus"
      [size]="12"
      class="pointer-events-none absolute hidden text-on-accent peer-indeterminate:inline-flex"
    />
  `,
  host: { class: 'relative inline-grid size-4 shrink-0 place-items-center align-middle' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Checkbox {
  readonly checked = model(false);
  readonly indeterminate = input(false);
  readonly disabled = input(false);
  readonly label = input<string | null>(null);
  readonly inputId = input<string | null>(null);

  protected toggle(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      this.checked.set(event.target.checked);
    }
  }
}
