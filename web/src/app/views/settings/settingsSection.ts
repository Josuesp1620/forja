export type SettingsBlockKey =
  'invite' | 'users' | 'languages' | 'formats' | 'company' | 'companies' | 'developer' | 'audit';

export interface SettingsBlockEntry {
  key: SettingsBlockKey;
  title: string;
  description: string;
}

export interface SettingsSection {
  key: string;
  title: string;
  blocks: SettingsBlockEntry[];
}
