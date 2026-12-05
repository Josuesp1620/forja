import { Injectable, computed, inject } from '@angular/core';
import { QueryClient, injectQuery } from '@tanstack/angular-query';
import { SessionApi } from '../api/sessionApi';
import type { SessionInfo } from '../api/types/sessionInfo';

@Injectable({ providedIn: 'root' })
export class SessionStore {
  private readonly sessionApi = inject(SessionApi);
  private readonly queryClient = inject(QueryClient);
  // Reads what `ensureSession` (the route guard) and `login` put in the cache; it never fetches on its own.
  private readonly session = injectQuery(() => ({ ...this.sessionApi.sessionQuery(), enabled: false }));

  readonly user = computed(() => this.session.data()?.user ?? null);
  readonly company = computed(() => this.session.data()?.company ?? null);
  readonly companies = computed(() => this.session.data()?.companies ?? []);

  /** Resolves the session, or null when nobody is logged in. */
  async ensureSession(): Promise<SessionInfo | null> {
    try {
      return await this.queryClient.query(this.sessionApi.sessionQuery());
    } catch {
      return null;
    }
  }

  async login(login: string, password: string): Promise<void> {
    const session = await this.sessionApi.login(login, password);
    this.queryClient.clear();
    this.queryClient.setQueryData(SessionApi.queryKey, session);
  }

  async logout(): Promise<void> {
    await this.sessionApi.logout().catch(() => undefined);
    this.queryClient.clear();
  }
}
