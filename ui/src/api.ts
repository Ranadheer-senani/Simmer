import type {
  BootstrapResponse,
  EvalReport,
  FeedResponse,
  Interest,
  Mode,
  SavedResponse,
  UserSummary,
} from "./types";

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(path, {
    headers: { "content-type": "application/json" },
    ...init,
  });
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
    return request<FeedResponse>(`/api/users/${encodeURIComponent(userId)}/feed?${q}`);
  },

  updateProfile: (userId: string, interests: Interest[]) =>
    request<UserSummary>(`/api/users/${encodeURIComponent(userId)}/profile`, {
      method: "PUT",
      body: JSON.stringify({ interests }),
    }),

  createUser: (name: string, interests: Interest[]) =>
    request<UserSummary>("/api/users", {
      method: "POST",
      body: JSON.stringify({ name, interests }),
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
