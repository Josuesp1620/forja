import { Injectable, inject, signal } from '@angular/core';
import { RecordApi } from '../../core/api/recordApi';
import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/viewArch';
import { formFieldNames } from './formLayout';
import { FormState } from './formState';

/** Shared by every node and widget of one form; provided by `FormView`, which keeps the signals current. */
@Injectable()
export class FormContext {
  private readonly recordApi = inject(RecordApi);
  readonly state = new FormState();
  readonly model = signal('');
  readonly recordId = signal<number | null>(null);
  readonly arch = signal<ArchElement | null>(null);
  readonly fields = signal<FieldDescriptions>({});
  readonly busy = signal(false);
  readonly invalidFieldNames = signal<ReadonlySet<string>>(new Set());
  /** Set by the form view: saves if needed, then runs `<button type="object">` with its evaluated `context`. */
  runObjectButton: (methodName: string, methodArguments?: object) => Promise<void> = () => Promise.resolve();

  /** A widget changed a field: computed fields of the form that depend on it are recomputed by the server. */
  async fieldChanged(fieldName: string): Promise<void> {
    if (!this.triggersOnchange(fieldName)) {
      return;
    }
    try {
      const values = await this.recordApi.onchange(this.model(), this.state.serializedValues(this.fields()), fieldName);
      this.state.applyComputed(values);
    } catch {
      // Saving reports what is wrong with the values.
    }
  }

  /** A writable computed field (its inverse), or a field a computed field of the form depends on. */
  private triggersOnchange(fieldName: string): boolean {
    const fields = this.fields();
    const changed = fields[fieldName];
    if (changed?.depends !== undefined && !changed.readonly) {
      return true;
    }
    return formFieldNames(this.arch(), fields).some((shown) =>
      (fields[shown]?.depends ?? []).some((dependency) => dependency.split('.')[0] === fieldName),
    );
  }
}
