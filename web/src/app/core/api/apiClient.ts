import { Injectable, inject } from '@angular/core';
import { Router } from '@angular/router';
import { DeveloperModeStore } from '../preferences/developerModeStore';
import { SimulationStore } from '../session/simulationStore';
import { ApiError } from './apiError';
import { isRecordObject, trustServerJson } from './narrow';

@Injectable({ providedIn: 'root' })
export class ApiClient {
  private readonly router = inject(Router);
  private readonly simulation = inject(SimulationStore);
  private readonly developerMode = inject(DeveloperModeStore);

  get<Result>(path: string): Promise<Result> {
    return this.request<Result>('GET', path);
  }

  post<Result>(path: string, body: unknown): Promise<Result> {
    return this.request<Result>('POST', path, body);
  }

  /** A multipart upload; the browser sets the content type with its boundary. */
  postForm<Result>(path: string, form: FormData): Promise<Result> {
    return this.send<Result>('POST', path, {}, form);
  }

  private request<Result>(method: string, path: string, body?: unknown): Promise<Result> {
    return body === undefined
      ? this.send<Result>(method, path, {})
      : this.send<Result>(method, path, { 'Content-Type': 'application/json' }, JSON.stringify(body));
  }

  private async send<Result>(
    method: string,
    path: string,
    headers: Record<string, string>,
    body?: BodyInit,
  ): Promise<Result> {
    let response: Response;
    const simulated = this.simulation.user();
    if (simulated) {
      headers[SimulationStore.header] = String(simulated.id);
    }
    if (this.developerMode.enabled()) {
      headers[DeveloperModeStore.header] = DeveloperModeStore.headerValue;
    }
    try {
      response = await fetch(`/api/v1${path}`, {
        method,
        credentials: 'same-origin',
        headers,
        ...(body === undefined ? {} : { body }),
      });
    } catch {
      throw new ApiError(0, 'network', 'network');
    }
    if (response.ok) {
      return trustServerJson<Result>(response.status === 204 ? undefined : await response.json());
    }
    const error = await this.readError(response);
    if (error.isUnauthorized && !path.startsWith('/session')) {
      void this.router.navigate(['/login'], { queryParams: { redirect: this.router.url } });
    }
    throw error;
  }

  private async readError(response: Response): Promise<ApiError> {
    const json: unknown = await response.json().catch(() => null);
    const error = isRecordObject(json) && isRecordObject(json['error']) ? json['error'] : {};
    const code = typeof error['code'] === 'string' ? error['code'] : 'internal';
    const message = typeof error['message'] === 'string' ? error['message'] : response.statusText;
    return new ApiError(response.status, code, message);
  }
}
