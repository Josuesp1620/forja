/** Who a permission or field access entry applies to: a role, a user, or everyone. */
export interface PermissionSubject {
  key: string;
  kind: 'everyone' | 'role' | 'user';
  id: number | null;
  name: string;
}
