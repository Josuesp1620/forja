import { ChangeDetectionStrategy, Component, computed, inject, input, numberAttribute } from '@angular/core';
import { RouterOutlet } from '@angular/router';
import { Navbar } from './navbar';
import { MenuStore } from './menuStore';

/** Layout of everything inside an app: its navbar on top and the routed screen below. */
@Component({
  selector: 'crisol-app-shell',
  imports: [Navbar, RouterOutlet],
  template: `
    <crisol-navbar [app]="app()" />
    <main class="flex min-h-0 flex-1 flex-col"><router-outlet /></main>
  `,
  host: { class: 'flex h-dvh flex-col' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AppShell {
  private readonly menuStore = inject(MenuStore);
  readonly menuId = input.required({ transform: numberAttribute });
  protected readonly app = computed(() => this.menuStore.app(this.menuId()));
}
