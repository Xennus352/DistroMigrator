import {
  createContext,
  useCallback,
  useContext,
  useMemo,
  useState,
  type ReactNode,
} from "react";

export type IslandKind = "info" | "progress" | "success" | "error" | "recommendation";

export type IslandAction = {
  label: string;
  onClick: () => void;
  tone?: "primary" | "quiet";
};

export type IslandNotice = {
  id: string;
  kind: IslandKind;
  title: string;
  message: string;
  detail?: string;
  progress?: number;
  progressLabel?: string;
  actions?: IslandAction[];
  dismissible?: boolean;
  silent?: boolean;
  createdAt: number;
};

type NoticePatch = Partial<Omit<IslandNotice, "id" | "createdAt">>;

type DynamicIslandContextValue = {
  notice: IslandNotice | null;
  notices: IslandNotice[];
  push: (notice: Omit<IslandNotice, "id" | "createdAt"> & { id?: string }) => string;
  update: (id: string, patch: NoticePatch) => void;
  dismiss: (id: string) => void;
  clear: () => void;
};

const DynamicIslandContext = createContext<DynamicIslandContextValue | null>(null);

function noticeId(prefix: string) {
  return `${prefix}-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
}

function priority(kind: IslandKind) {
  return { error: 5, progress: 4, recommendation: 3, success: 2, info: 1 }[kind];
}

export function DynamicIslandProvider({ children }: { children: ReactNode }) {
  const [notices, setNotices] = useState<IslandNotice[]>([]);

  const push = useCallback(
    (input: Omit<IslandNotice, "id" | "createdAt"> & { id?: string }) => {
      const id = input.id ?? noticeId(input.kind);
      const notice: IslandNotice = {
        ...input,
        id,
        createdAt: Date.now(),
      };
      // The island is a single-slot surface: a new notice replaces the active
      // one instead of stacking, so one event can never render several
      // notifications (which used to look like the toast appeared 3 times).
      setNotices([notice]);
      return id;
    },
    [],
  );

  const update = useCallback((id: string, patch: NoticePatch) => {
    setNotices((current) =>
      current.map((notice) => (notice.id === id ? { ...notice, ...patch } : notice)),
    );
  }, []);

  const dismiss = useCallback((id: string) => {
    setNotices((current) => current.filter((notice) => notice.id !== id));
  }, []);

  const clear = useCallback(() => setNotices([]), []);

  const sorted = useMemo(
    () => [...notices].sort((left, right) => priority(right.kind) - priority(left.kind)),
    [notices],
  );

  const value = useMemo(
    () => ({ notice: sorted[0] ?? null, notices: sorted, push, update, dismiss, clear }),
    [sorted, push, update, dismiss, clear],
  );

  return <DynamicIslandContext.Provider value={value}>{children}</DynamicIslandContext.Provider>;
}

export function useDynamicIsland() {
  const context = useContext(DynamicIslandContext);
  if (!context) throw new Error("useDynamicIsland must be used inside DynamicIslandProvider");
  return context;
}
