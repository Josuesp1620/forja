export interface ModelPermissionSummary {
  model: string;
  operations: string[];
  /** Operations limited to some records. */
  limited: string[];
  fields: [string, string][];
}

/** `POST /permissions/simulate`. */
export interface PermissionSummary {
  user_id: number;
  models: ModelPermissionSummary[];
}
