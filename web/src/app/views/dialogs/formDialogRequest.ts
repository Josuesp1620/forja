/** A form opened in a dialog (a window action with `target: new`): an existing record or a new one with defaults. */
export interface FormDialogRequest {
  model: string;
  resId: number | null;
  title: string;
  /** `default_<field>` entries fill the fields of a new record. */
  context: Record<string, unknown>;
  /** External identifier of the form view to show; null for the model's primary form. */
  viewXmlId: string | null;
}
