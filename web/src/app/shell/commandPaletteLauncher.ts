import { Dialog } from '@angular/cdk/dialog';
import { Overlay } from '@angular/cdk/overlay';
import { Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { CommandPalette } from './commandPalette';

@Injectable({ providedIn: 'root' })
export class CommandPaletteLauncher {
  private readonly dialog = inject(Dialog);
  private readonly overlay = inject(Overlay);
  private readonly transloco = inject(TranslocoService);

  open(): void {
    if (this.dialog.openDialogs.some((dialogRef) => dialogRef.componentInstance instanceof CommandPalette)) {
      return;
    }
    this.dialog.open(CommandPalette, {
      ariaLabel: this.transloco.translate('palette.title'),
      backdropClass: 'bg-overlay',
      positionStrategy: this.overlay.position().global().centerHorizontally().top('12vh'),
    });
  }
}
