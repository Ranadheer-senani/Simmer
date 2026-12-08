import { useMemo, useState } from "react";
import type { BootstrapResponse, Interest } from "../types";
import { initials } from "../api";
import { TagPicker } from "./TagPicker";

interface Props {
  boot: BootstrapResponse;
  onLogin: (identifier: string, interests?: Interest[]) => Promise<void>;
}

export function LoginScreen({ boot, onLogin }: Props) {
  const [mode, setMode] = useState<"pick" | "create">("pick");
  const [query, setQuery] = useState("");
  const [name, setName] = useState("");
  const [interests, setInterests] = useState<Interest[]>([]);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const users = useMemo(() => {
    const q = query.trim().toLowerCase();
    return boot.users
      .filter((user) => q === "" || user.name.toLowerCase().includes(q))
      .slice(0, 40);
  }, [boot.users, query]);

  const signIn = async (identifier: string, picks?: Interest[]) => {
    setBusy(identifier);
    setError(null);
    try {
      await onLogin(identifier, picks);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Could not sign in");
      setBusy(null);
    }
  };

  return (
    <div className="login-screen">
      <div className="login-art" aria-hidden>
        <span className="login-orbit one" />
        <span className="login-orbit two" />
        <span className="login-orbit three" />
        <div className="login-art-plate">🍲</div>
      </div>

      <div className="login-card">
        <div className="login-brand">
          Simmer<span>.</span>
        </div>
        <p className="login-tagline">
          A collaborative recipe feed with a generative safety net. Sign in with a name —
          no password, just identity.
        </p>

        <div className="segmented login-tabs">
          <button
            type="button"
            className={mode === "pick" ? "active" : ""}
            onClick={() => setMode("pick")}
          >
            Pick a cook
          </button>
          <button
            type="button"
            className={mode === "create" ? "active" : ""}
            onClick={() => setMode("create")}
          >
            New profile
          </button>
        </div>

        {error && <div className="error-banner">{error}</div>}

        {mode === "pick" ? (
          <>
            <input
              className="search"
              type="search"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              placeholder="Search demo cooks and community profiles…"
              aria-label="Search profiles"
            />
            <div className="login-user-list">
              {users.map((user) => (
                <button
                  key={user.id}
                  type="button"
                  className="login-user"
                  onClick={() => signIn(user.id)}
                  disabled={busy !== null}
                >
                  <span className="avatar big">{initials(user.name)}</span>
                  <span className="login-user-text">
                    <span className="login-user-name">
                      {user.name}
                      {user.preset && <span className="preset-badge">demo</span>}
                    </span>
                    <span className="login-user-bio">{user.bio}</span>
                    <span className="login-user-meta">
                      {user.interestCount} interests · {user.likeCount} saved
                    </span>
                  </span>
                  <span className="login-user-go">
                    {busy === user.id ? "…" : "→"}
                  </span>
                </button>
              ))}
              {users.length === 0 && (
                <div className="saved-empty">No cook matches “{query}”. Create a new profile instead.</div>
              )}
            </div>
          </>
        ) : (
          <>
            <label className="field">
              <span>Your name or handle</span>
              <input
                autoFocus
                value={name}
                onChange={(event) => setName(event.target.value)}
                placeholder="e.g. Ash, weeknight noodle person"
                maxLength={40}
              />
            </label>
            <div className="field">
              <span>Interests ({interests.length})</span>
              <TagPicker
                tags={boot.tags}
                interests={interests}
                onToggle={(tag) =>
                  setInterests((current) =>
                    current.some((i) => i.tag === tag)
                      ? current.filter((i) => i.tag !== tag)
                      : [...current, { tag, weight: 0.8 }],
                  )
                }
              />
            </div>
            <button
              type="button"
              className="cta full"
              onClick={() => signIn(name.trim(), interests)}
              disabled={busy !== null || !name.trim() || interests.length === 0}
            >
              {busy ? "Creating…" : "Create profile & sign in"}
            </button>
            <p className="login-note">
              New profiles start with zero saves, so the engine leans on generation until
              neighbours emerge.
            </p>
          </>
        )}

        <div className="login-footer">
          {boot.stats.users} cooks · {boot.stats.recipes} recipes ·{" "}
          {boot.stats.uploaded} shared by the community
        </div>
      </div>
    </div>
  );
}
