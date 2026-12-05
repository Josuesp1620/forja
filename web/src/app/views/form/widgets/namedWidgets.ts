import type { Type } from '@angular/core';
import type { FieldWidget } from './fieldWidget';
import { UserPrivilegesWidget } from './userPrivilegesWidget';

/** Widgets a view names with `widget="..."`, used instead of the field type's. */
export const namedWidgets: Readonly<Record<string, Type<FieldWidget>>> = {
  user_privileges: UserPrivilegesWidget,
};
