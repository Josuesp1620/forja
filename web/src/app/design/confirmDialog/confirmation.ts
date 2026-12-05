import { Dialog } from '@angular/cdk/dialog';
import { Injectable, inject } from '@angular/core';
import { firstValueFrom } from 'rxjs';
import { ConfirmDialog, type ConfirmDialogData } from './confirmDialog';

@Injectable({ providedIn: 'root' })
export class Confirmation {
  private readonly dialog = inject(Dialog);

  async ask(data: ConfirmDialogData): Promise<boolean> {
    const dialogRef = this.dialog.open<boolean, ConfirmDialogData>(ConfirmDialog, {
      data,
      ariaLabel: data.title,
      backdropClass: 'bg-overlay',
    });
    return (await firstValueFrom(dialogRef.closed)) === true;
  }
}
