/** Who a permission or field access entry applies to: a group, a user, or everyone. */
export interface PermissionSubject {
  key: string;
  kind: 'everyone' | 'group' | 'user';
  id: number | null;
  name: string;
}
