import { ChangeDetectionStrategy, Component } from '@angular/core';
import { AppLauncher } from '../../shell/appLauncher';
import { Systray } from '../../shell/systray';

/** Home: the app launcher over the brand backdrop. */
@Component({
  selector: 'fj-home-page',
  imports: [AppLauncher, Systray],
  template: `
    <header class="flex h-13 items-center gap-1 px-3.5 md:h-12 md:pr-3 md:pl-2">
      <span class="text-lg font-semibold md:hidden">Forja</span>
      <fj-systray />
    </header>
    <main><fj-app-launcher /></main>
  `,
  host: { class: 'block min-h-dvh home-backdrop' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class HomePage {}
