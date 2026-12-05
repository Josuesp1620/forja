import type { Type } from '@angular/core';
import { AttachmentPreviewWidget } from './attachmentPreviewWidget';
import { BinaryWidget } from './binaryWidget';
import { CodeWidget } from './codeWidget';
import type { FieldWidget } from './fieldWidget';
import { ImageWidget } from './imageWidget';
import { UserPrivilegesWidget } from './userPrivilegesWidget';

/** Widgets a view names with `widget="..."`, used instead of the field type's. */
export const namedWidgets: Readonly<Record<string, Type<FieldWidget>>> = {
  attachment_preview: AttachmentPreviewWidget,
  binary: BinaryWidget,
  code: CodeWidget,
  image: ImageWidget,
  user_privileges: UserPrivilegesWidget,
};
