import { Injectable, computed, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { MenuApi } from '../core/api/menuApi';
import type { MenuItem, WindowAction } from '../core/api/types/menuItem';
import { DeveloperModeStore } from '../core/preferences/developerModeStore';
import type { MenuDestination, NavigationEntry, NavigationLink, NavigationSection } from './navigationEntry';
import { ActionStack } from './router/actionStack';
import { CrisolUrl } from './router/crisolUrl';

/** The menu tree of the session and everything derived from it: apps, navbar entries and URLs. */
@Injectable({ providedIn: 'root' })
export class MenuStore {
  static readonly settingsPath = 'settings';

  private readonly developerMode = inject(DeveloperModeStore);
  private readonly transloco = inject(TranslocoService);
  private readonly menuApi = inject(MenuApi);
  private readonly crisolUrl = inject(CrisolUrl);
  private readonly actionStack = inject(ActionStack);
  private readonly menus = injectQuery(() => this.menuApi.menusQuery());

  readonly isPending = computed(() => this.menus.isPending());
  readonly error = computed(() => this.menus.error());
  readonly apps = computed(() => this.menus.data() ?? []);

  readonly destinations = computed<MenuDestination[]>(() =>
    this.apps().flatMap((app) => [
      { label: app.name, path: '', url: this.appUrl(app), icon: app.icon ?? null, color: app.color ?? null },
      ...this.leaves(app)
        .filter((leaf) => this.isVisible(leaf.menu))
        .map((leaf) => ({
          label: leaf.menu.name,
          path: [app.name, ...leaf.parents].join(' / '),
          url: this.actionUrl(leaf.action),
          icon: app.icon ?? null,
          color: app.color ?? null,
        })),
    ]),
  );

  /** The app a window action belongs to: the root menu above a menu that opens it. */
  appOfAction(actionId: number): MenuItem | null {
    return this.apps().find((app) => this.leaves(app).some((leaf) => leaf.action.id === actionId)) ?? null;
  }

  settingsApp(): MenuItem | null {
    return this.apps().find((app) => this.isSettingsApp(app)) ?? null;
  }

  /** URL of the first action on a model, for links such as "Manage users" in Settings. */
  findActionUrl(model: string): string | null {
    for (const app of this.apps()) {
      const leaf = this.leaves(app).find((candidate) => candidate.action.model === model);
      if (leaf) {
        return this.actionUrl(leaf.action);
      }
    }
    return null;
  }

  /**
   * The Settings app is the one that manages users: the menu API has no client actions yet, so the general
   * settings page is attached to it on the client.
   */
  isSettingsApp(app: MenuItem): boolean {
    return this.leaves(app).some((leaf) => leaf.action.model === 'res.users');
  }

  appUrl(app: MenuItem): string {
    if (this.isSettingsApp(app)) {
      return this.settingsUrl();
    }
    const first = this.leaves(app).find((leaf) => this.isVisible(leaf.menu));
    return first ? this.actionUrl(first.action) : CrisolUrl.root;
  }

  actionUrl(action: WindowAction): string {
    return this.crisolUrl.serialize(this.actionStack.of(action.path));
  }

  /** The general settings screen, a client screen with Odoo's `settings` path. */
  settingsUrl(): string {
    return this.crisolUrl.serialize(this.actionStack.of(MenuStore.settingsPath));
  }

  /** Navbar entries of an app: leaves are links, submenus are dropdowns with one section per nested submenu. */
  navigation(app: MenuItem): NavigationEntry[] {
    const entries: NavigationEntry[] = [];
    if (this.isSettingsApp(app)) {
      entries.push({
        kind: 'link',
        label: this.transloco.translate('settings.general'),
        url: this.settingsUrl(),
      });
    }
    for (const child of app.children) {
      if (child.children.length === 0) {
        if (child.action && !this.isTechnical(child)) {
          entries.push({ kind: 'link', label: child.name, url: this.actionUrl(child.action) });
        }
        continue;
      }
      const sections = this.sections(child);
      if (sections.length > 0) {
        entries.push({ kind: 'dropdown', label: child.name, sections });
      }
    }
    const technical = this.leaves(app).filter((leaf) => this.isTechnical(leaf.menu));
    if (this.developerMode.enabled() && technical.length > 0) {
      const links = technical.map((leaf) => ({ label: leaf.menu.name, url: this.actionUrl(leaf.action) }));
      entries.push({
        kind: 'dropdown',
        label: this.transloco.translate('shell.technical'),
        sections: [{ heading: null, links }],
      });
    }
    return entries;
  }

  private sections(submenu: MenuItem): NavigationSection[] {
    const directLinks: NavigationLink[] = [];
    const nested: NavigationSection[] = [];
    for (const child of submenu.children) {
      if (child.children.length > 0) {
        const links = this.leaves(child)
          .filter((leaf) => !this.isTechnical(leaf.menu))
          .map((leaf) => ({ label: leaf.menu.name, url: this.actionUrl(leaf.action) }));
        if (links.length > 0) {
          nested.push({ heading: child.name, links });
        }
      } else if (child.action && !this.isTechnical(child)) {
        directLinks.push({ label: child.name, url: this.actionUrl(child.action) });
      }
    }
    return directLinks.length > 0 ? [{ heading: null, links: directLinks }, ...nested] : nested;
  }

  private leaves(
    menu: MenuItem,
    parents: string[] = [],
  ): { menu: MenuItem; action: WindowAction; parents: string[] }[] {
    return menu.children.flatMap((child) => {
      const own = child.action ? [{ menu: child, action: child.action, parents }] : [];
      return [...own, ...this.leaves(child, child.children.length > 0 ? [...parents, child.name] : parents)];
    });
  }

  /** Technical menus (models of the `ir.` namespace, as in Odoo) only show in developer mode. */
  private isTechnical(menu: MenuItem): boolean {
    return menu.action?.model.startsWith('ir.') ?? false;
  }

  private isVisible(menu: MenuItem): boolean {
    return !this.isTechnical(menu) || this.developerMode.enabled();
  }
}
