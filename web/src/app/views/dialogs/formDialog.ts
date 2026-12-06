import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { ChangeDetectionStrategy, Component, computed, effect, inject, untracked } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ErrorDescriber } from '../../core/api/errorDescriber';
import { ModelApi } from '../../core/api/modelApi';
import { isRecordObject } from '../../core/api/narrow';
import { RecordApi } from '../../core/api/recordApi';
import type { RecordValues } from '../../core/api/types/recordValues';
import type { ArchElement } from '../../core/api/types/viewArch';
import { evaluateExpression, evaluateModifier } from '../../core/expressions/expressionEvaluator';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import { FormContext } from '../form/formContext';
import { describeFormLayout, formFieldNames } from '../form/formLayout';
import { FormSkeleton } from '../form/formSkeleton';
import { FormNode } from '../form/nodes/formNode';
import { RecordEditor } from '../form/recordEditor';
import { childElements } from '../shared/archQueries';
import type { FormDialogRequest } from './formDialogRequest';

/**
 * A form in a dialog, Odoo's `target: new` window actions (wizards, My Preferences): the sheet of the form view and
 * the buttons of its `<footer>`. An object button saves the record, calls its method and closes the dialog with what
 * the method answered, which `ActionRunner` follows; `special="cancel"` closes it.
 */
@Component({
  selector: 'crisol-form-dialog',
  imports: [Button, FormNode, FormSkeleton, Icon, TranslocoPipe],
  providers: [FormContext, RecordEditor],
  templateUrl: './formDialog.html',
  host: {
    class: 'flex max-h-[90vh] w-[min(94vw,760px)] flex-col overflow-hidden rounded-xl bg-surface shadow-overlay',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FormDialog {
  static readonly defaultPrefix = 'default_';
  static readonly cancelSpecial = 'cancel';

  protected readonly request = inject<FormDialogRequest>(DIALOG_DATA);
  private readonly dialogRef = inject(DialogRef);
  protected readonly form = inject(FormContext);
  private readonly editor = inject(RecordEditor);
  private readonly modelApi = inject(ModelApi);
  private readonly recordApi = inject(RecordApi);
  private readonly errorDescriber = inject(ErrorDescriber);

  private readonly fieldsQuery = injectQuery(() => this.modelApi.fieldsQuery(this.request.model));
  private readonly viewQuery = injectQuery(() =>
    this.modelApi.viewQuery(this.request.model, 'form', this.request.viewXmlId),
  );
  private readonly arch = computed(() => this.viewQuery.data()?.arch ?? null);
  private readonly fields = computed(() => this.fieldsQuery.data() ?? {});
  private readonly fieldNames = computed(() => formFieldNames(this.arch(), this.fields()));
  private readonly recordQuery = injectQuery(() => ({
    ...this.recordApi.readQuery(this.request.model, [this.request.resId ?? 0], this.fieldNames()),
    enabled: this.request.resId !== null && this.fieldNames().length > 0,
  }));

  protected readonly title = computed(() => this.request.title || this.arch()?.attrs['string'] || '');
  protected readonly sheetNodes = computed(() => describeFormLayout(this.arch()).sheetNodes);
  protected readonly footerButtons = computed(() => {
    const arch = this.arch();
    return arch ? FormDialog.footerButtons(arch) : [];
  });
  protected readonly loading = computed(
    () =>
      this.fieldsQuery.isPending() ||
      this.viewQuery.isPending() ||
      (this.request.resId !== null && this.recordQuery.isPending()),
  );
  protected readonly setupError = computed(
    () => this.fieldsQuery.error() ?? this.viewQuery.error() ?? this.recordQuery.error(),
  );

  constructor() {
    effect(() => {
      this.form.model.set(this.request.model);
      this.form.fields.set(this.fields());
      this.form.arch.set(this.arch());
      this.form.recordId.set(this.request.resId);
    });
    effect(() => {
      const record = this.recordQuery.data()?.[0] ?? null;
      untracked(() => {
        this.form.state.record.set(record);
      });
    });
    this.form.state.changes.set(this.defaults());
    this.form.runObjectButton = (methodName, methodArguments) => this.runMethod(methodName, methodArguments ?? {});
  }

  protected describe(error: unknown): string {
    return this.errorDescriber.describe(error);
  }

  protected visible(button: ArchElement): boolean {
    return !evaluateModifier(button.attrs['invisible'], this.form.state.values());
  }

  protected highlighted(button: ArchElement): boolean {
    return (
      (button.attrs['class'] ?? '').includes('btn-primary') || (button.attrs['class'] ?? '').includes('oe_highlight')
    );
  }

  protected async press(button: ArchElement): Promise<void> {
    if (button.attrs['special'] === FormDialog.cancelSpecial) {
      this.dialogRef.close(null);
      return;
    }
    const methodName = button.attrs['name'];
    if (button.attrs['type'] === 'object' && methodName) {
      const context = evaluateExpression(button.attrs['context'], this.form.state.values());
      await this.runMethod(methodName, isRecordObject(context) ? context : {});
    }
  }

  private async runMethod(methodName: string, methodArguments: object): Promise<void> {
    const outcome = await this.editor.callMethod(methodName, methodArguments);
    if (outcome !== null) {
      this.dialogRef.close(outcome.result ?? null);
    }
  }

  /** `default_<field>` entries of the action's context, for a new record. */
  private defaults(): RecordValues {
    if (this.request.resId !== null) {
      return {};
    }
    const values: RecordValues = {};
    for (const [key, value] of Object.entries(this.request.context)) {
      const isFieldValue =
        typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean' || value === null;
      if (key.startsWith(FormDialog.defaultPrefix) && isFieldValue) {
        values[key.slice(FormDialog.defaultPrefix.length)] = value;
      }
    }
    return values;
  }

  private static footerButtons(element: ArchElement): ArchElement[] {
    return childElements(element).flatMap((child) =>
      child.tag === 'footer'
        ? childElements(child).filter((button) => button.tag === 'button')
        : FormDialog.footerButtons(child),
    );
  }
}
