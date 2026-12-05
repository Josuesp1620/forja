/** An operation of a model: standard (`read`) or named by a method (`confirm`). */
export interface PermissionOperation {
  name: string;
  method: string | false;
  description: string | false;
}
