import type { Routes } from '@angular/router';
import { sessionGuard } from './core/session/sessionGuard';
import { HomePage } from './pages/home/homePage';
import { LoginPage } from './pages/login/loginPage';
import { NotFoundPage } from './pages/notFound/notFoundPage';
import { actionStackMatcher } from './shell/router/actionStackMatcher';
import { unsavedChangesGuard } from './views/form/unsavedChangesGuard';

export const appRoutes: Routes = [
  { path: 'login', component: LoginPage, title: 'Crisol' },
  { path: '', pathMatch: 'full', redirectTo: 'crisol' },
  { path: 'crisol', pathMatch: 'full', component: HomePage, canActivate: [sessionGuard], title: 'Crisol' },
  {
    matcher: actionStackMatcher,
    loadComponent: () => import('./pages/actionStack/actionStackPage').then((module) => module.ActionStackPage),
    canActivate: [sessionGuard],
    canDeactivate: [unsavedChangesGuard],
    title: 'Crisol',
  },
  { path: '**', component: NotFoundPage },
];
