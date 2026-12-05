import { ChangeDetectionStrategy, Component, input } from '@angular/core';

@Component({
  selector: 'crisol-settings-block',
  template: `
    <div class="flex items-center gap-2.5">
      <ng-content select="[blockToggle]" />
      <h3 class="font-semibold">{{ title() }}</h3>
    </div>
    <p class="mt-0.5 mb-2 text-md text-muted">{{ description() }}</p>
    <ng-content />
  `,
  host: { class: 'my-1.5 block border-l-2 border-line py-1 pl-4' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SettingsBlock {
  readonly title = input.required<string>();
  readonly description = input.required<string>();
}
