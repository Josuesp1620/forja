import { inject } from '@angular/core';
import { Router, type CanActivateFn } from '@angular/router';
import { SessionStore } from './sessionStore';

export const sessionGuard: CanActivateFn = async (_route, state) => {
  const router = inject(Router);
  const session = await inject(SessionStore).ensureSession();
  return session === null ? router.createUrlTree(['/login'], { queryParams: { redirect: state.url } }) : true;
};
