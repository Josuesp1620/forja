import { ChangeDetectionStrategy, Component, computed, inject, input, viewChild } from '@angular/core';
import { ActionPage } from '../action/actionPage';
import { NotFoundPage } from '../notFound/notFoundPage';
import { ListSkeleton } from '../../views/list/listSkeleton';
import { FormView } from '../../views/form/formView';
import type { LeaveConfirmation } from '../../views/form/unsavedChangesGuard';
import { SettingsView } from '../../views/settings/settingsView';
import { CollectionStateStore } from '../../views/controlPanel/collectionStateStore';
import { PermissionScreen } from '../../views/permissions/permissionScreen';
import { isClientViewType } from '../../core/api/types/clientViewType';
import { AppShell } from '../../shell/appShell';
import { MenuStore } from '../../shell/menuStore';
import { ActionResolver } from '../../shell/router/actionResolver';
import { CrisolUrl } from '../../shell/router/crisolUrl';

/**
 * Every URL under `/crisol/…`: the breadcrumb stack of the URL, its top entry shown as a list or kanban, a form or
 * the general settings, inside the app the action belongs to. Anything outside the grammar is not found.
 */
@Component({
  selector: 'crisol-action-stack-page',
  imports: [ActionPage, AppShell, FormView, ListSkeleton, NotFoundPage, PermissionScreen, SettingsView],
  template: `
    @if (isSettings()) {
      <crisol-app-shell [app]="menuStore.settingsApp()"><crisol-settings-view /></crisol-app-shell>
    } @else if (trail(); as trail) {
      <crisol-app-shell [app]="app()">
        @for (screen of [screenKey()]; track screen) {
          @if (trail.at(-1)?.resId === null) {
            @if (clientView(); as view) {
              <crisol-permission-screen [trail]="trail" [viewType]="view" />
            } @else {
              <crisol-action-page [trail]="trail" />
            }
          } @else {
            <crisol-form-view [trail]="trail" />
          }
        }
      </crisol-app-shell>
    } @else if (parsedStack() !== null && resolver.isPending()) {
      <crisol-app-shell><crisol-list-skeleton class="m-4" /></crisol-app-shell>
    } @else {
      <crisol-not-found-page />
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ActionStackPage implements LeaveConfirmation {
  protected readonly menuStore = inject(MenuStore);
  protected readonly resolver = inject(ActionResolver);
  private readonly stateStore = inject(CollectionStateStore);
  private readonly crisolUrl = inject(CrisolUrl);

  /** The URL after `/crisol/`, set by `actionStackMatcher`. */
  readonly stack = input.required<string>();

  private readonly formView = viewChild(FormView);
  protected readonly parsedStack = computed(() => this.crisolUrl.parseSegments(this.stack().split('/')));
  protected readonly isSettings = computed(() => {
    const stack = this.parsedStack();
    return (
      stack?.length === 1 &&
      stack[0]?.path === MenuStore.settingsPath &&
      stack[0].activeId === null &&
      stack[0].resId === null
    );
  });
  protected readonly trail = computed(() => {
    const stack = this.parsedStack();
    return stack && stack.length > 0 ? this.resolver.resolve(stack) : null;
  });
  /** The app of the deepest action that has a menu, as Odoo deduces it from the action. */
  protected readonly app = computed(() => {
    const trail = this.trail() ?? [];
    for (const entry of [...trail].reverse()) {
      const app = this.menuStore.appOfAction(entry.action.id);
      if (app) {
        return app;
      }
    }
    return null;
  });
  /** The screen the client draws for the top action, when its active view type is one. */
  protected readonly clientView = computed(() => {
    const action = this.trail()?.at(-1)?.action;
    if (!action) {
      return null;
    }
    const viewType = this.stateStore.for(action.id).activeViewType(action.view_modes);
    return isClientViewType(viewType) ? viewType : null;
  });
  /** A new screen per breadcrumb level and action; the pager keeps the same form. */
  protected readonly screenKey = computed(() => {
    const trail = this.trail() ?? [];
    return `${trail.length}:${trail.at(-1)?.action.id ?? ''}`;
  });

  canLeave(): Promise<boolean> {
    return this.formView()?.canLeave() ?? Promise.resolve(true);
  }
}
