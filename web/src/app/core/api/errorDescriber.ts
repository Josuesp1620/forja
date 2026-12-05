import { Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { ApiError } from './apiError';

/** Server messages arrive translated; only transport and unexpected failures need our own text. */
@Injectable({ providedIn: 'root' })
export class ErrorDescriber {
  private readonly transloco = inject(TranslocoService);

  describe(error: unknown): string {
    if (error instanceof ApiError) {
      if (error.isApprovalRequired) {
        return this.transloco.translate('errors.approvalRequired');
      }
      if (error.isNetwork) {
        return this.transloco.translate('errors.network');
      }
      if (error.code === 'payload_too_large') {
        return this.transloco.translate('errors.tooLarge');
      }
      if (error.status >= 500) {
        return this.transloco.translate('errors.server');
      }
      return error.message || this.transloco.translate('errors.unknown');
    }
    return this.transloco.translate('errors.unknown');
  }
}
