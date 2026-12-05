export type AccessDecision = 'allowed' | 'denied' | 'approval';

export type AccessReason =
  'granted' | 'no_grant' | 'prohibited' | 'outside_scope' | 'company' | 'condition' | 'approval';

export interface ConditionVerdict {
  id: number;
  operation: string;
  rule: string;
  otherwise: 'deny' | 'approval';
  met: boolean | null;
}

export interface GrantVerdict {
  id: number;
  name: string;
  effect: 'allow' | 'restrict' | 'deny';
  group_id: number | null;
  user_id: number | null;
  operations: string[];
  scope: string;
  domain: string | null;
  applies: boolean;
  covers: boolean;
  matches: boolean | null;
  conditions: ConditionVerdict[];
}

/** `POST /permissions/explain`. */
export interface AccessExplanation {
  user_id: number;
  model: string;
  operation: string;
  record_id: number | null;
  decision: AccessDecision;
  reason: AccessReason;
  deciding_grant_ids: number[];
  grants: GrantVerdict[];
  fields: [string, string][];
}

export interface ExplainRequest {
  user_id: number;
  model: string;
  operation: string;
  record_id?: number;
}
