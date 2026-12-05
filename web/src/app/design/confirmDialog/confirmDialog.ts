import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { Button } from '../button/button';
import { Dialog } from '../dialog/dialog';

export interface ConfirmDialogData {
  title: string;
  message: string;
  confirmLabel: string;
  cancelLabel: string;
  danger: boolean;
}

@Component({
  selector: 'fj-confirm-dialog',
  imports: [Button, Dialog],
  template: `
    <fj-dialog [title]="data.title">
      {{ data.message }}
      <ng-container dialogActions>
        <button fj-button type="button" (click)="dialogRef.close(false)">{{ data.cancelLabel }}</button>
        <button
          fj-button
          type="button"
          cdkFocusInitial
          [variant]="data.danger ? 'danger' : 'primary'"
          (click)="dialogRef.close(true)"
        >
          {{ data.confirmLabel }}
        </button>
      </ng-container>
    </fj-dialog>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ConfirmDialog {
  protected readonly data = inject<ConfirmDialogData>(DIALOG_DATA);
  protected readonly dialogRef = inject<DialogRef<boolean>>(DialogRef);
}
