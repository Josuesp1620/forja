export interface PrivilegeRole {
  id: number;
  name: string;
  comment: string | false;
  share: boolean;
  implied_ids: number[];
}

export interface Privilege {
  id: number;
  name: string;
  description: string | false;
  placeholder: string | false;
  groups: PrivilegeRole[];
}

export interface PrivilegeCategory {
  id: number;
  name: string;
  privileges: Privilege[];
}

/** `GET /permissions/privileges`: the lines of the user form. */
export interface PrivilegeCatalog {
  categories: PrivilegeCategory[];
  other_groups: PrivilegeRole[];
}
