import {
  createContext,
  useCallback,
  useContext,
  useEffect,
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

export type ActivityRecord = Pick<IslandNotice, "id" | "kind" | "title" | "message" | "createdAt">;

type NoticePatch = Partial<Omit<IslandNotice, "id" | "createdAt">>;

type DynamicIslandContextValue = {
  notice: IslandNotice | null;
  notices: IslandNotice[];
  activities: ActivityRecord[];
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
  const [activities, setActivities] = useState<ActivityRecord[]>(() => {
    try {
      const stored = localStorage.getItem("distromigrator-activity-v1");
      if (!stored) return [];
      const parsed: unknown = JSON.parse(stored);
      return Array.isArray(parsed) ? parsed.filter((item): item is ActivityRecord => Boolean(item && typeof item.id === "string" && typeof item.kind === "string" && typeof item.title === "string" && typeof item.message === "string" && typeof item.createdAt === "number")).slice(-150) : [];
    } catch { return []; }
  });

  const record = useCallback((entry: ActivityRecord) => {
    setActivities((current) => {
      const exists = current.some((item) => item.id === entry.id);
      const next = exists ? current.map((item) => item.id === entry.id ? entry : item) : [...current, entry].slice(-150);
      return next;
    });
  }, []);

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
      record({ id, kind: notice.kind, title: notice.title, message: notice.message, createdAt: notice.createdAt });
      return id;
    },
    [record],
  );

  const update = useCallback((id: string, patch: NoticePatch) => {
    setNotices((current) =>
      current.map((notice) => (notice.id === id ? { ...notice, ...patch } : notice)),
    );
    setActivities((current) => {
      const notice = notices.find((item) => item.id === id);
      if (!notice) return current;
      return current.map((item) => item.id === id ? { ...item, kind: patch.kind ?? item.kind, title: patch.title ?? item.title, message: patch.message ?? item.message, createdAt: notice.createdAt } : item);
    });
  }, [notices]);

  useEffect(() => {
    try { localStorage.setItem("distromigrator-activity-v1", JSON.stringify(activities)); }
    catch { /* Activity remains available for this session. */ }
  }, [activities]);

  const dismiss = useCallback((id: string) => {
    setNotices((current) => current.filter((notice) => notice.id !== id));
  }, []);

  const clear = useCallback(() => setNotices([]), []);

  const sorted = useMemo(
    () => [...notices].sort((left, right) => priority(right.kind) - priority(left.kind)),
    [notices],
  );

  const value = useMemo(
    () => ({ notice: sorted[0] ?? null, notices: sorted, activities, push, update, dismiss, clear }),
    [sorted, activities, push, update, dismiss, clear],
  );

  return <DynamicIslandContext.Provider value={value}>{children}</DynamicIslandContext.Provider>;
}

export function useDynamicIsland() {
  const context = useContext(DynamicIslandContext);
  if (!context) throw new Error("useDynamicIsland must be used inside DynamicIslandProvider");
  return context;
}
