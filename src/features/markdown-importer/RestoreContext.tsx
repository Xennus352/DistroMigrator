import { createContext, useContext, useState, type Dispatch, type ReactNode, type SetStateAction } from "react";
import type { BackupDocument, CommandPreview, RestoreItem } from "../../types";

export type StatusFilter =
  | "not-installed"
  | "installed-latest"
  | "update-available"
  | "convertible"
  | "unavailable"
  | "selected";

export type VersionPreference = "exact" | "latest";

type RestoreStateContextValue = {
  document: BackupDocument | null;
  setDocument: Dispatch<SetStateAction<BackupDocument | null>>;
  items: RestoreItem[];
  setItems: Dispatch<SetStateAction<RestoreItem[]>>;
  warnings: string[];
  setWarnings: Dispatch<SetStateAction<string[]>>;
  commands: CommandPreview[];
  setCommands: Dispatch<SetStateAction<CommandPreview[]>>;
  selected: Set<string>;
  setSelected: Dispatch<SetStateAction<Set<string>>>;
  versionPrefs: Record<string, VersionPreference>;
  setVersionPrefs: Dispatch<SetStateAction<Record<string, VersionPreference>>>;
  defaultVersionMode: VersionPreference;
  setDefaultVersionMode: Dispatch<SetStateAction<VersionPreference>>;
  doneManagers: Set<string>;
  setDoneManagers: Dispatch<SetStateAction<Set<string>>>;
  importedAt: number;
  setImportedAt: Dispatch<SetStateAction<number>>;
  installedAt: number;
  setInstalledAt: Dispatch<SetStateAction<number>>;
  searchQuery: string;
  setSearchQuery: Dispatch<SetStateAction<string>>;
  managerFilters: Set<string>;
  setManagerFilters: Dispatch<SetStateAction<Set<string>>>;
  statusFilters: Set<StatusFilter>;
  setStatusFilters: Dispatch<SetStateAction<Set<StatusFilter>>>;
  allowOnlineLookup: boolean;
  setAllowOnlineLookup: Dispatch<SetStateAction<boolean>>;
};

const RestoreStateContext = createContext<RestoreStateContextValue | null>(null);

export function RestoreStateProvider({ children }: { children: ReactNode }) {
  const [document, setDocument] = useState<BackupDocument | null>(null);
  const [items, setItems] = useState<RestoreItem[]>([]);
  const [warnings, setWarnings] = useState<string[]>([]);
  const [commands, setCommands] = useState<CommandPreview[]>([]);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [versionPrefs, setVersionPrefs] = useState<Record<string, VersionPreference>>({});
  const [defaultVersionMode, setDefaultVersionMode] = useState<VersionPreference>("exact");
  const [doneManagers, setDoneManagers] = useState<Set<string>>(new Set());
  const [importedAt, setImportedAt] = useState(0);
  const [installedAt, setInstalledAt] = useState(0);
  const [searchQuery, setSearchQuery] = useState("");
  const [managerFilters, setManagerFilters] = useState<Set<string>>(new Set());
  const [statusFilters, setStatusFilters] = useState<Set<StatusFilter>>(new Set());
  const [allowOnlineLookup, setAllowOnlineLookup] = useState(false);

  return (
    <RestoreStateContext.Provider
      value={{
        document,
        setDocument,
        items,
        setItems,
        warnings,
        setWarnings,
        commands,
        setCommands,
        selected,
        setSelected,
        versionPrefs,
        setVersionPrefs,
        defaultVersionMode,
        setDefaultVersionMode,
        doneManagers,
        setDoneManagers,
        importedAt,
        setImportedAt,
        installedAt,
        setInstalledAt,
        searchQuery,
        setSearchQuery,
        managerFilters,
        setManagerFilters,
        statusFilters,
        setStatusFilters,
        allowOnlineLookup,
        setAllowOnlineLookup,
      }}
    >
      {children}
    </RestoreStateContext.Provider>
  );
}

export function useRestoreState() {
  const ctx = useContext(RestoreStateContext);
  if (!ctx) throw new Error("useRestoreState must be used inside RestoreStateProvider");
  return ctx;
}
