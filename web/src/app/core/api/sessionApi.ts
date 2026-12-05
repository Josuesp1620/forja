import { Injectable, inject } from '@angular/core';
import { queryOptions } from '@tanstack/angular-query';
import { ApiClient } from './apiClient';
import type { SessionInfo } from './types/sessionInfo';

@Injectable({ providedIn: 'root' })
export class SessionApi {
  static readonly queryKey = ['session'] as const;
  private readonly client = inject(ApiClient);

  sessionQuery() {
    return queryOptions({
      queryKey: SessionApi.queryKey,
      queryFn: () => this.client.get<SessionInfo>('/session'),
      staleTime: Infinity,
      retry: false,
    });
  }

  login(login: string, password: string): Promise<SessionInfo> {
    return this.client.post<SessionInfo>('/session/login', { login, password });
  }

  logout(): Promise<void> {
    return this.client.post<undefined>('/session/logout', {});
  }
}
