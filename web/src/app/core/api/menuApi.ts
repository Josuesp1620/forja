import { Injectable, inject } from '@angular/core';
import { queryOptions } from '@tanstack/angular-query';
import { DeveloperModeStore } from '../preferences/developerModeStore';
import { ApiClient } from './apiClient';
import type { MenuItem, WindowAction } from './types/menuItem';

@Injectable({ providedIn: 'root' })
export class MenuApi {
  private readonly client = inject(ApiClient);
  private readonly developerMode = inject(DeveloperModeStore);

  menusQuery() {
    return queryOptions({
      queryKey: ['menus', this.developerMode.enabled()] as const,
      queryFn: () => this.client.get<MenuItem[]>('/menus'),
      staleTime: Infinity,
    });
  }

  actionsQuery() {
    return queryOptions({
      queryKey: ['actions'] as const,
      queryFn: () => this.client.get<WindowAction[]>('/actions'),
      staleTime: Infinity,
    });
  }
}
