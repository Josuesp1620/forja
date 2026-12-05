import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';

@Component({
  selector: 'crisol-radio',
  template: `
    <label class="inline-flex cursor-pointer items-center gap-1.5" [class.text-ink]="checked()">
      <input
        type="radio"
        class="size-3.5 shrink-0 cursor-pointer appearance-none rounded-full border-[1.5px] border-line-strong bg-surface
          checked:border-4 checked:border-accent disabled:cursor-not-allowed"
        [name]="name()"
        [checked]="checked()"
        [disabled]="disabled()"
        (change)="selected.emit()"
      />
      <ng-content />
    </label>
  `,
  host: { class: 'inline-flex text-muted' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Radio {
  readonly name = input.required<string>();
  readonly checked = input(false);
  readonly disabled = input(false);
  readonly selected = output();
}
