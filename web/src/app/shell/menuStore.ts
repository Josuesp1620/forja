import { Injectable, computed, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { MenuApi } from '../core/api/menuApi';
import type { MenuItem, WindowAction } from '../core/api/types/menuItem';
import { DeveloperModeStore } from '../core/preferences/developerModeStore';
import type { MenuDestination, NavigationEntry, NavigationLink, NavigationSection } from './navigationEntry';

export interface ResolvedAction {
  app: MenuItem;
  menu: MenuItem;
  action: WindowAction;
}

/** The menu tree of the session and everything derived from it: apps, navbar entries and URLs. */
@Injectable({ providedIn: 'root' })
export class MenuStore {
  private readonly developerMode = inject(DeveloperModeStore);
  private readonly transloco = inject(TranslocoService);
  private readonly menuApi = inject(MenuApi);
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
          url: this.actionUrl(app.id, leaf.action.id),
          icon: app.icon ?? null,
          color: app.color ?? null,
        })),
    ]),
  );

  app(menuId: number): MenuItem | null {
    return this.apps().find((app) => app.id === menuId) ?? null;
  }

  resolveAction(menuId: number, actionId: number): ResolvedAction | null {
    const app = this.app(menuId);
    const leaf = app ? this.leaves(app).find((candidate) => candidate.action.id === actionId) : undefined;
    return app && leaf ? { app, menu: leaf.menu, action: leaf.action } : null;
  }

  /** URL of the first action on a model, for links such as "Manage users" in Settings. */
  findActionUrl(model: string): string | null {
    for (const app of this.apps()) {
      const leaf = this.leaves(app).find((candidate) => candidate.action.model === model);
      if (leaf) {
        return this.actionUrl(app.id, leaf.action.id);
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
      return this.settingsUrl(app.id);
    }
    const first = this.leaves(app).find((leaf) => this.isVisible(leaf.menu));
    return first ? this.actionUrl(app.id, first.action.id) : `/app/${app.id}`;
  }

  actionUrl(menuId: number, actionId: number): string {
    return `/app/${menuId}/action/${actionId}`;
  }

  settingsUrl(menuId: number): string {
    return `/app/${menuId}/settings`;
  }

  /** Navbar entries of an app: leaves are links, submenus are dropdowns with one section per nested submenu. */
  navigation(app: MenuItem): NavigationEntry[] {
    const entries: NavigationEntry[] = [];
    if (this.isSettingsApp(app)) {
      entries.push({
        kind: 'link',
        label: this.transloco.translate('settings.general'),
        url: this.settingsUrl(app.id),
      });
    }
    for (const child of app.children) {
      if (child.children.length === 0) {
        if (child.action && !this.isTechnical(child)) {
          entries.push({ kind: 'link', label: child.name, url: this.actionUrl(app.id, child.action.id) });
        }
        continue;
      }
      const sections = this.sections(app.id, child);
      if (sections.length > 0) {
        entries.push({ kind: 'dropdown', label: child.name, sections });
      }
    }
    const technical = this.leaves(app).filter((leaf) => this.isTechnical(leaf.menu));
    if (this.developerMode.enabled() && technical.length > 0) {
      const links = technical.map((leaf) => ({ label: leaf.menu.name, url: this.actionUrl(app.id, leaf.action.id) }));
      entries.push({
        kind: 'dropdown',
        label: this.transloco.translate('shell.technical'),
        sections: [{ heading: null, links }],
      });
    }
    return entries;
  }

  private sections(menuId: number, submenu: MenuItem): NavigationSection[] {
    const directLinks: NavigationLink[] = [];
    const nested: NavigationSection[] = [];
    for (const child of submenu.children) {
      if (child.children.length > 0) {
        const links = this.leaves(child)
          .filter((leaf) => !this.isTechnical(leaf.menu))
          .map((leaf) => ({ label: leaf.menu.name, url: this.actionUrl(menuId, leaf.action.id) }));
        if (links.length > 0) {
          nested.push({ heading: child.name, links });
        }
      } else if (child.action && !this.isTechnical(child)) {
        directLinks.push({ label: child.name, url: this.actionUrl(menuId, child.action.id) });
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
