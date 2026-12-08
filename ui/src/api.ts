import type {
  Analysis,
  BootstrapResponse,
  EvalReport,
  FeedResponse,
  Filters,
  Interest,
  Mode,
  Recipe,
  SavedResponse,
  SessionResponse,
  UploadDraft,
  UploadResponse,
  UserSummary,
} from "./types";

let token: string | null = null;

export function setToken(next: string | null) {
  token = next;
}

export function getToken(): string | null {
  return token;
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const headers: Record<string, string> = {
    "content-type": "application/json",
    ...(init?.headers as Record<string, string> | undefined),
  };
  if (token) headers.authorization = `Bearer ${token}`;
  const res = await fetch(path, { ...init, headers });
  if (!res.ok) {
    let message = `${res.status} ${res.statusText}`;
    try {
      const body = (await res.json()) as { error?: string };
      if (body.error) message = body.error;
    } catch {
      /* keep status text */
    }
    throw new Error(message);
  }
  return (await res.json()) as T;
}

export interface FeedParams {
  threshold: number;
  mode: Mode;
  seed: number;
  page?: number;
  synthesis?: boolean;
  filters?: Filters;
}

function filterParams(filters: Filters | undefined, q: URLSearchParams) {
  if (!filters) return;
  if (filters.diet) q.set("diet", filters.diet);
  if (filters.glutenFree) q.set("glutenFree", "true");
  if (filters.dairyFree) q.set("dairyFree", "true");
  if (filters.lowCarb) q.set("lowCarb", "true");
  if (filters.highProtein) q.set("highProtein", "true");
  if (filters.maxTime > 0) q.set("maxTime", String(filters.maxTime));
  if (filters.maxKcal > 0) q.set("maxKcal", String(filters.maxKcal));
  if (filters.minProtein > 0) q.set("minProtein", String(filters.minProtein));
  if (filters.maxCarbs > 0) q.set("maxCarbs", String(filters.maxCarbs));
  if (filters.maxFat > 0) q.set("maxFat", String(filters.maxFat));
  if (filters.dish) q.set("dish", filters.dish);
  if (filters.technique) q.set("technique", filters.technique);
}

export const api = {
  bootstrap: () => request<BootstrapResponse>("/api/bootstrap"),

  feed: (userId: string, params: FeedParams) => {
    const q = new URLSearchParams({
      threshold: params.threshold.toFixed(3),
      mode: params.mode,
      seed: String(params.seed),
      page: String(params.page ?? 12),
      synthesis: String(params.synthesis ?? true),
    });
    filterParams(params.filters, q);
    return request<FeedResponse>(`/api/users/${encodeURIComponent(userId)}/feed?${q}`);
  },

  login: (identifier: string, interests: Interest[] = []) =>
    request<SessionResponse>("/api/auth/login", {
      method: "POST",
      body: JSON.stringify({ identifier, interests }),
    }),

  me: () => request<SessionResponse>("/api/auth/me"),

  logout: () =>
    request<{ ok: boolean }>("/api/auth/logout", {
      method: "POST",
      body: JSON.stringify({ token }),
    }),

  updateProfile: (userId: string, interests: Interest[]) =>
    request<UserSummary>(`/api/users/${encodeURIComponent(userId)}/profile`, {
      method: "PUT",
      body: JSON.stringify({ interests }),
    }),

  like: (userId: string, itemId: string, liked: boolean) =>
    request<{ ok: boolean; likeCount: number }>(
      `/api/users/${encodeURIComponent(userId)}/likes`,
      {
        method: "POST",
        body: JSON.stringify({ itemId, liked }),
      },
    ),

  saved: (userId: string) =>
    request<SavedResponse>(`/api/users/${encodeURIComponent(userId)}/saved`),

  community: (filters?: Filters, limit = 40) => {
    const q = new URLSearchParams({ limit: String(limit) });
    filterParams(filters, q);
    return request<Recipe[]>(`/api/community?${q}`);
  },

  analyze: (draft: UploadDraft) =>
    request<Analysis>("/api/recipes/analyze", {
      method: "POST",
      body: JSON.stringify(draft),
    }),

  upload: (userId: string, draft: UploadDraft) =>
    request<UploadResponse>(`/api/users/${encodeURIComponent(userId)}/recipes`, {
      method: "POST",
      body: JSON.stringify(draft),
    }),

  eval: (threshold: number, page = 10) =>
    request<EvalReport>(
      `/api/eval?threshold=${threshold.toFixed(3)}&page=${page}`,
      { method: "POST" },
    ),

  reset: () => request<BootstrapResponse>("/api/reset", { method: "POST" }),
};

export function pct(value: number, digits = 0): string {
  return `${(value * 100).toFixed(digits)}%`;
}

export function initials(name: string): string {
  return name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((part) => part[0]?.toUpperCase() ?? "")
    .join("");
}
