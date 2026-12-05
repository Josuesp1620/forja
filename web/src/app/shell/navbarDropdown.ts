import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { MenuTrigger } from '@angular/aria/menu';
import { Router } from '@angular/router';
import { Icon } from '../design/icon/icon';
import { MenuHeading } from '../design/menu/menuHeading';
import { MenuItem } from '../design/menu/menuItem';
import { MenuPanel } from '../design/menu/menuPanel';
import type { NavigationSection } from './navigationEntry';

@Component({
  selector: 'fj-navbar-dropdown',
  imports: [Icon, MenuHeading, MenuItem, MenuPanel, MenuTrigger],
  template: `
    <button
      type="button"
      ngMenuTrigger
      #trigger="ngMenuTrigger"
      class="flex h-8.5 items-center gap-1 rounded-md px-2.5 font-medium hover:bg-sunken"
      [class.bg-accent-soft]="trigger.expanded()"
      [class.text-accent]="trigger.expanded()"
      [menu]="panel.menu"
    >
      {{ label() }}
      <fj-icon name="chevronDown" [size]="14" />
    </button>
    <fj-menu-panel #panel width="w-70" (itemSelected)="open($event)">
      @for (section of sections(); track $index) {
        @if (section.heading; as heading) {
          <fj-menu-heading>{{ heading }}</fj-menu-heading>
        }
        @for (link of section.links; track link.url) {
          <fj-menu-item [value]="link.url">{{ link.label }}</fj-menu-item>
        }
      }
    </fj-menu-panel>
  `,
  host: { class: 'relative' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class NavbarDropdown {
  private readonly router = inject(Router);
  readonly label = input.required<string>();
  readonly sections = input.required<NavigationSection[]>();

  protected open(url: string | undefined): void {
    if (url) {
      void this.router.navigateByUrl(url);
    }
  }
}
