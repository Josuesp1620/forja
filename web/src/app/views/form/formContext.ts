import { Injectable, signal } from '@angular/core';
import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/viewArch';
import { FormState } from './formState';

/** Shared by every node and widget of one form; provided by `FormView`, which keeps the signals current. */
@Injectable()
export class FormContext {
  readonly state = new FormState();
  readonly model = signal('');
  readonly recordId = signal<number | null>(null);
  readonly arch = signal<ArchElement | null>(null);
  readonly fields = signal<FieldDescriptions>({});
  readonly busy = signal(false);
  readonly invalidFieldNames = signal<ReadonlySet<string>>(new Set());
  /** Set by the form view: saves if needed, then runs `<button type="object">` with its evaluated `context`. */
  runObjectButton: (methodName: string, methodArguments?: object) => Promise<void> = () => Promise.resolve();
}
