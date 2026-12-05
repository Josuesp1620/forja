import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { MenuTrigger } from '@angular/aria/menu';
import { Router } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { ContentUrls } from '../core/api/contentUrls';
import { SessionStore } from '../core/session/sessionStore';
import { Avatar } from '../design/avatar/avatar';
import { Icon } from '../design/icon/icon';
import { MenuItem } from '../design/menu/menuItem';
import { MenuPanel } from '../design/menu/menuPanel';
import { MenuSeparator } from '../design/menu/menuSeparator';
import { MenuStore } from './menuStore';

@Component({
  selector: 'crisol-systray',
  imports: [Avatar, Icon, MenuItem, MenuPanel, MenuSeparator, MenuTrigger, TranslocoPipe],
  template: `
    @if (sessionStore.company(); as company) {
      <span class="hidden items-center gap-1.5 font-medium text-ink sm:flex">{{ company.name }}</span>
    }
    @if (sessionStore.user(); as user) {
      <div class="relative">
        <button
          type="button"
          ngMenuTrigger
          class="flex rounded-lg"
          [menu]="panel.menu"
          [attr.aria-label]="'shell.userMenu' | transloco"
        >
          <crisol-avatar [name]="user.name" [src]="avatarUrl(user.id)" />
        </button>
        <crisol-menu-panel #panel align="end" (itemSelected)="choose($event)">
          <div class="px-2.5 pt-1 pb-2">
            <p class="font-semibold">{{ user.name }}</p>
            <p class="text-sm text-muted">{{ user.login }}</p>
          </div>
          <crisol-menu-separator />
          @if (settingsUrl(); as url) {
            <crisol-menu-item [value]="url"
              ><crisol-icon name="gear" [size]="16" />{{ 'shell.settings' | transloco }}</crisol-menu-item
            >
          }
          <crisol-menu-item value="logout"
            ><crisol-icon name="logout" [size]="16" />{{ 'shell.logout' | transloco }}</crisol-menu-item
          >
        </crisol-menu-panel>
      </div>
    }
  `,
  host: { class: 'ml-auto flex items-center gap-3.5 text-muted' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Systray {
  protected readonly sessionStore = inject(SessionStore);
  private readonly contentUrls = inject(ContentUrls);
  private readonly menuStore = inject(MenuStore);
  private readonly router = inject(Router);

  protected readonly settingsUrl = computed(() => (this.menuStore.settingsApp() ? this.menuStore.settingsUrl() : null));

  /** The user's picture: the image of their contact, an initial avatar when it has none. */
  protected avatarUrl(userId: number): string {
    return this.contentUrls.image('res.users', userId, 'image_128', 128);
  }

  protected async choose(value: string | undefined): Promise<void> {
    if (value === 'logout') {
      await this.sessionStore.logout();
      await this.router.navigateByUrl('/login');
    } else if (value) {
      await this.router.navigateByUrl(value);
    }
  }
}
