import { Dialog } from '@angular/cdk/dialog';
import { Injectable, inject } from '@angular/core';
import { firstValueFrom } from 'rxjs';
import { isRecordObject, trustServerJson } from '../../core/api/narrow';
import type { MethodAction, WindowActionResult } from '../../core/api/types/methodAction';
import type { FormDialogRequest } from './formDialogRequest';

/** Opens a window action in the main area: its model and record. */
export type CurrentActionOpener = (model: string, resId: number | null) => Promise<void>;

/**
 * Follows what a method answered, as Odoo's action service: `reload` reloads the page, a window action with
 * `target: new` opens its form in a dialog (and follows what that dialog's buttons answer), any other window action
 * opens in the main area.
 */
@Injectable({ providedIn: 'root' })
export class ActionRunner {
  static readonly reloadTag = 'reload';
  static readonly dialogTarget = 'new';

  private readonly dialog = inject(Dialog);

  async run(result: unknown, openCurrent: CurrentActionOpener | null = null): Promise<void> {
    if (!isRecordObject(result)) {
      return;
    }
    const action = trustServerJson<MethodAction>(result);
    if (action.type === 'ir.actions.client' && action.tag === ActionRunner.reloadTag) {
      window.location.reload();
    } else if (action.type === 'ir.actions.act_window') {
      const resId = typeof action.res_id === 'number' ? action.res_id : null;
      if (action.target === ActionRunner.dialogTarget) {
        await this.run(await this.openDialog(action, resId), openCurrent);
      } else if (openCurrent) {
        await openCurrent(action.res_model, resId);
      }
    }
  }

  /** Resolves to what the dialog's button answered, null when it was closed. */
  private async openDialog(action: WindowActionResult, resId: number | null): Promise<unknown> {
    const formView = action.views?.find(([, viewType]) => viewType === 'form')?.[0];
    const request: FormDialogRequest = {
      model: action.res_model,
      resId,
      title: action.name ?? '',
      context: action.context ?? {},
      viewXmlId: typeof formView === 'string' ? formView : null,
    };
    // Loaded on demand: the dialog renders forms, whose widgets run actions through this service.
    const { FormDialog } = await import('./formDialog');
    const dialogRef = this.dialog.open<unknown, FormDialogRequest>(FormDialog, {
      data: request,
      ariaLabel: request.title,
      backdropClass: 'bg-overlay',
    });
    return (await firstValueFrom(dialogRef.closed)) ?? null;
  }
}
