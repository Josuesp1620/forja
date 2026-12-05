import { Injectable, inject } from '@angular/core';
import { queryOptions } from '@tanstack/angular-query';
import { ApiClient } from './apiClient';
import type { AccessExplanation, ExplainRequest } from './types/accessExplanation';
import type { PermissionOperation } from './types/permissionOperation';
import type { PermissionSummary } from './types/permissionSummary';
import type { PrivilegeCatalog } from './types/privilegeCatalog';

/** The permission engine's endpoints (`docs/08-permissions.md`). */
@Injectable({ providedIn: 'root' })
export class PermissionApi {
  private readonly client = inject(ApiClient);

  operationsQuery(model: string) {
    return queryOptions({
      queryKey: ['permissions', 'operations', model] as const,
      queryFn: () => this.client.get<PermissionOperation[]>(`/permissions/operations/${model}`),
      staleTime: Infinity,
    });
  }

  privilegesQuery() {
    return queryOptions({
      queryKey: ['permissions', 'privileges'] as const,
      queryFn: () => this.client.get<PrivilegeCatalog>('/permissions/privileges'),
      staleTime: 60_000,
    });
  }

  explain(request: ExplainRequest): Promise<AccessExplanation> {
    return this.client.post<AccessExplanation>('/permissions/explain', request);
  }

  simulate(userId: number, models: string[]): Promise<PermissionSummary> {
    return this.client.post<PermissionSummary>('/permissions/simulate', { user_id: userId, models });
  }
}
