import type { Routes } from '@angular/router';
import { sessionGuard } from './core/session/sessionGuard';
import { HomePage } from './pages/home/homePage';
import { LoginPage } from './pages/login/loginPage';
import { NotFoundPage } from './pages/notFound/notFoundPage';
import { unsavedChangesGuard } from './views/form/unsavedChangesGuard';

export const appRoutes: Routes = [
  { path: 'login', component: LoginPage, title: 'Crisol' },
  { path: '', component: HomePage, canActivate: [sessionGuard], title: 'Crisol' },
  {
    path: 'app/:menuId',
    loadComponent: () => import('./shell/appShell').then((module) => module.AppShell),
    canActivate: [sessionGuard],
    title: 'Crisol',
    children: [
      {
        path: 'action/:actionId',
        loadComponent: () => import('./pages/action/actionPage').then((module) => module.ActionPage),
      },
      {
        path: 'action/:actionId/:recordId',
        loadComponent: () => import('./pages/record/recordPage').then((module) => module.RecordPage),
        canDeactivate: [unsavedChangesGuard],
      },
      {
        path: 'settings',
        loadComponent: () => import('./pages/settings/settingsPage').then((module) => module.SettingsPage),
      },
    ],
  },
  { path: '**', component: NotFoundPage },
];
