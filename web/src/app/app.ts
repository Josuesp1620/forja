import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { RouterOutlet } from '@angular/router';
import { SessionStore } from './core/session/sessionStore';
import { ToastOutlet } from './design/toast/toastOutlet';
import { CommandPaletteLauncher } from './shell/commandPaletteLauncher';

@Component({
  selector: 'crisol-root',
  imports: [RouterOutlet, ToastOutlet],
  template: `<router-outlet /><crisol-toast-outlet />`,
  host: { '(document:keydown)': 'openPaletteOnShortcut($event)' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class App {
  private readonly sessionStore = inject(SessionStore);
  private readonly paletteLauncher = inject(CommandPaletteLauncher);

  protected openPaletteOnShortcut(event: KeyboardEvent): void {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k' && this.sessionStore.user()) {
      event.preventDefault();
      this.paletteLauncher.open();
    }
  }
}
