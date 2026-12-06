/** A module the save installs or uninstalls, as `res.config.settings.module_changes` lists it. */
export interface ChangedModule {
  name: string;
  summary: string;
}

export interface ModuleChanges {
  install: ChangedModule[];
  uninstall: ChangedModule[];
}
