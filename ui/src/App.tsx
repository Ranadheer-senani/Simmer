import { useEffect, useMemo, useRef, useState } from "react";
import { api } from "./api";
import type {
  BootstrapResponse,
  FeedCard,
  FeedResponse,
  Interest,
  Mode,
  SavedResponse,
} from "./types";
import { CreateUserModal } from "./components/CreateUserModal";
import { EvalPanel } from "./components/EvalPanel";
import { MetricsStrip } from "./components/MetricsStrip";
import { RecipeCard } from "./components/RecipeCard";
import { RecipeModal } from "./components/RecipeModal";
import { SavedModal } from "./components/SavedModal";
import { Sidebar } from "./components/Sidebar";

export default function App() {
  const [boot, setBoot] = useState<BootstrapResponse | null>(null);
  const [userId, setUserId] = useState("");
  const [threshold, setThreshold] = useState(0.45);
  const [mode, setMode] = useState<Mode>("hybrid");
  const [synthesis, setSynthesis] = useState(true);
  const [seed, setSeed] = useState(() => Math.floor(Math.random() * 1_000_000_000));
  const [feed, setFeed] = useState<FeedResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [booting, setBooting] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [selected, setSelected] = useState<FeedCard | null>(null);
  const [showCreate, setShowCreate] = useState(false);
  const [showSaved, setShowSaved] = useState(false);
  const [saved, setSaved] = useState<SavedResponse | null>(null);
  const [savedLoading, setSavedLoading] = useState(false);
  const [savedError, setSavedError] = useState<string | null>(null);

  const requestId = useRef(0);
  const pendingInterests = useRef<Interest[] | null>(null);
  const saveTimer = useRef<number | undefined>(undefined);

  useEffect(() => {
    api
      .bootstrap()
      .then((data) => {
        setBoot(data);
        const preferred =
          data.users.find((user) => user.id === "u-maya") ?? data.users[0];
        if (preferred) setUserId(preferred.id);
        setThreshold(data.defaults.threshold);
        setMode((data.defaults.mode as Mode) ?? "hybrid");
        setSynthesis(data.defaults.synthesis);
        setBooting(false);
      })
      .catch((err) => {
        setError(err instanceof Error ? err.message : "Could not reach the engine");
        setBooting(false);
      });
  }, []);

  useEffect(() => {
    if (!userId) return;
    const timer = window.setTimeout(() => {
      const id = ++requestId.current;
      setLoading(true);
      api
        .feed(userId, { threshold, mode, seed, synthesis })
        .then((data) => {
          if (id !== requestId.current) return;
          setFeed({
            ...data,
            interests: pendingInterests.current ?? data.interests,
          });
          setError(null);
        })
        .catch((err) => {
          if (id !== requestId.current) return;
          setError(err instanceof Error ? err.message : "Could not load the feed");
        })
        .finally(() => {
          if (id === requestId.current) setLoading(false);
        });
    }, 140);
    return () => window.clearTimeout(timer);
  }, [userId, threshold, mode, seed, synthesis]);

  useEffect(
    () => () => {
      if (saveTimer.current) window.clearTimeout(saveTimer.current);
    },
    [],
  );

  const tagLabels = useMemo(() => {
    const map: Record<string, string> = {};
    for (const tag of boot?.tags ?? []) map[tag.id] = tag.label;
    return map;
  }, [boot]);

  const userNames = useMemo(() => {
    const map: Record<string, string> = {};
    for (const user of boot?.users ?? []) map[user.id] = user.name;
    return map;
  }, [boot]);

  useEffect(() => {
    if (!showSaved || !userId) return;
    let cancelled = false;
    setSavedLoading(true);
    setSavedError(null);
    api
      .saved(userId)
      .then((data) => {
        if (!cancelled) setSaved(data);
      })
      .catch((err) => {
        if (!cancelled) {
          setSavedError(err instanceof Error ? err.message : "Could not load saved recipes");
        }
      })
      .finally(() => {
        if (!cancelled) setSavedLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [showSaved, userId, feed?.user.likeCount]);

  const toggleTag = (tag: string) => {
    const current = pendingInterests.current ?? feed?.interests ?? [];
    const next = current.some((interest) => interest.tag === tag)
      ? current.filter((interest) => interest.tag !== tag)
      : [...current, { tag, weight: 0.8 }];
    pendingInterests.current = next;
    setFeed((currentFeed) =>
      currentFeed ? { ...currentFeed, interests: next } : currentFeed,
    );

    if (!userId) return;
    if (saveTimer.current) window.clearTimeout(saveTimer.current);
    saveTimer.current = window.setTimeout(async () => {
      const toSave = pendingInterests.current ?? [];
      try {
        await api.updateProfile(userId, toSave);
        pendingInterests.current = null;
        setSeed((value) => value + 1);
      } catch (err) {
        pendingInterests.current = null;
        setError(err instanceof Error ? err.message : "Could not save interests");
      }
    }, 260);
  };

  const toggleLike = async (card: FeedCard) => {
    if (!userId) return;
    const liked = !card.liked;
    setFeed((current) =>
      current
        ? {
            ...current,
            user: {
              ...current.user,
              likeCount: Math.max(0, current.user.likeCount + (liked ? 1 : -1)),
            },
            cards: current.cards.map((entry) =>
              entry.recipe.id === card.recipe.id ? { ...entry, liked } : entry,
            ),
          }
        : current,
    );
    setSelected((current) =>
      current && current.recipe.id === card.recipe.id ? { ...current, liked } : current,
    );
    if (!liked) {
      setSaved((current) =>
        current
          ? {
              ...current,
              cards: current.cards.filter((entry) => entry.recipe.id !== card.recipe.id),
            }
          : current,
      );
    }
    try {
      await api.like(userId, card.recipe.id, liked);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Could not save that like");
      setFeed((current) =>
        current
          ? {
              ...current,
              user: {
                ...current.user,
                likeCount: Math.max(0, current.user.likeCount + (liked ? -1 : 1)),
              },
              cards: current.cards.map((entry) =>
                entry.recipe.id === card.recipe.id ? { ...entry, liked: !liked } : entry,
              ),
            }
          : current,
      );
    }
  };

  const createUser = async (name: string, interests: Interest[]) => {
    if (saveTimer.current) window.clearTimeout(saveTimer.current);
    saveTimer.current = undefined;
    const user = await api.createUser(name, interests);
    const fresh = await api.bootstrap();
    setBoot(fresh);
    pendingInterests.current = null;
    setUserId(user.id);
    setSelected(null);
    setShowCreate(false);
    setShowSaved(false);
    setSaved(null);
    setSeed((value) => value + 1);
  };

  const resetDemo = async () => {
    try {
      if (saveTimer.current) window.clearTimeout(saveTimer.current);
      saveTimer.current = undefined;
      const fresh = await api.reset();
      setBoot(fresh);
      pendingInterests.current = null;
      setFeed(null);
      setSelected(null);
      setShowSaved(false);
      setSaved(null);
      const preferred =
        fresh.users.find((user) => user.id === userId && user.preset) ??
        fresh.users.find((user) => user.preset) ??
        fresh.users[0];
      if (preferred) setUserId(preferred.id);
      setSeed((value) => value + 1);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Could not reset the demo");
    }
  };

  if (booting) {
    return (
      <div className="app boot">
        <div className="boot-mark">Simmer<span>.</span></div>
        <p>Seeding 200 users and 500+ recipes…</p>
      </div>
    );
  }

  if (!boot) {
    return (
      <div className="app boot">
        <div className="boot-mark">Simmer<span>.</span></div>
        <p className="error-text">{error ?? "Engine unavailable."}</p>
        <p className="boot-help">
          Start the Rust server with <code>cargo run -p simmer-server</code>.
        </p>
      </div>
    );
  }

  const debug = feed?.debug;
  const branch = debug?.branch ?? "generative";

  return (
    <div className="app">
      <header className="topbar">
        <div className="brand">
          <div className="logo">
            Simmer<span>.</span>
          </div>
          <div className="tagline">
            collaborative filtering, with a generative safety net
          </div>
        </div>
        <div className="topbar-right">
          <span className="pill">{boot.stats.users} users</span>
          <span className="pill">{boot.stats.recipes} recipes</span>
          <span className="pill live">
            <span className="live-dot" /> Rust engine
          </span>
        </div>
      </header>

      {error && (
        <div className="error-banner global" onClick={() => setError(null)} role="alert">
          {error} <span className="dismiss">×</span>
        </div>
      )}

      <div className="layout">
        <Sidebar
          boot={boot}
          feed={feed}
          userId={userId}
          threshold={threshold}
          mode={mode}
          synthesis={synthesis}
          refreshing={loading}
          onUser={(id) => {
            if (saveTimer.current) window.clearTimeout(saveTimer.current);
            saveTimer.current = undefined;
            pendingInterests.current = null;
            setShowSaved(false);
            setUserId(id);
            setSelected(null);
          }}
          onThreshold={setThreshold}
          onMode={setMode}
          onSynthesis={setSynthesis}
          onToggleTag={toggleTag}
          onCreate={() => setShowCreate(true)}
          onSaved={() => setShowSaved(true)}
          onRefresh={() => setSeed((value) => value + 1)}
          onReset={resetDemo}
        />

        <main className="main">
          <RouteBanner
            branch={branch}
            threshold={threshold}
            qualified={debug?.qualifiedCount ?? 0}
            best={debug?.bestSim ?? 0}
            generated={debug?.generatedCount ?? 0}
            note={debug?.note}
            mode={mode}
          />

          {feed && <MetricsStrip metrics={feed.metrics} />}

          <div className="feed-head">
            <div>
              <h1>For {feed?.user.name ?? "you"}</h1>
              <p className="feed-sub">
                {feed
                  ? `${feed.cards.length} cards · ${Math.round(threshold * 100)}% match threshold · ${
                      mode === "cf" ? "neighbors only" : mode === "gen" ? "generated only" : "hybrid"
                    }`
                  : "Loading your feed…"}
              </p>
            </div>
            <button
              type="button"
              className="refresh small"
              onClick={() => setSeed((value) => value + 1)}
              disabled={loading}
            >
              {loading ? "…" : "↻ New page"}
            </button>
          </div>

          {!feed && loading ? (
            <div className="feed">
              {Array.from({ length: 6 }).map((_, index) => (
                <div key={index} className="card skeleton">
                  <div className="skeleton-cover" />
                  <div className="skeleton-body">
                    <div className="skeleton-line short" />
                    <div className="skeleton-line" />
                    <div className="skeleton-line" />
                  </div>
                </div>
              ))}
            </div>
          ) : (
            <div className={`feed ${loading ? "is-loading" : ""}`}>
              {feed?.cards.map((card, index) => (
                <RecipeCard
                  key={`${card.recipe.id}-${index}`}
                  card={card}
                  onOpen={setSelected}
                  onLike={toggleLike}
                />
              ))}
            </div>
          )}

          <EvalPanel threshold={threshold} />

          <footer className="footer">
            <div>
              <strong>How it works</strong> — interests become IDF-weighted vectors; cosine
              similarity picks neighbors; if the best neighbor is below <code>x</code>, the recipe
              grammar composes cards from the active profile and writes them back into the corpus.
            </div>
            <div className="footer-meta">
              Deterministic seeds · no external APIs · React + Rust
            </div>
          </footer>
        </main>
      </div>

      {selected && (
        <RecipeModal
          card={selected}
          tagLabels={tagLabels}
          activeUserId={userId}
          userNames={userNames}
          onClose={() => setSelected(null)}
          onLike={toggleLike}
        />
      )}

      {showSaved && (
        <SavedModal
          cards={saved?.cards ?? []}
          loading={savedLoading}
          error={savedError}
          onClose={() => setShowSaved(false)}
          onOpen={(card) => {
            setShowSaved(false);
            setSelected(card);
          }}
          onUnlike={toggleLike}
        />
      )}

      {showCreate && (
        <CreateUserModal
          tags={boot.tags}
          onClose={() => setShowCreate(false)}
          onCreate={createUser}
        />
      )}
    </div>
  );
}

function RouteBanner({
  branch,
  threshold,
  qualified,
  best,
  generated,
  note,
  mode,
}: {
  branch: string;
  threshold: number;
  qualified: number;
  best: number;
  generated: number;
  note?: string;
  mode: Mode;
}) {
  if (mode === "gen") {
    return (
      <div className="route-banner gen">
        <div className="route-icon">✨</div>
        <div>
          <strong>Generation mode</strong>
          <p>{note ?? "Every card is composed from the active profile, ignoring neighbors."}</p>
        </div>
        <div className="route-stats">
          <span>{generated} generated</span>
        </div>
      </div>
    );
  }

  if (branch === "collaborative") {
    return (
      <div className="route-banner good">
        <div className="route-icon">👥</div>
        <div>
          <strong>
            Serving from {qualified} neighbor{qualified === 1 ? "" : "s"}
          </strong>
          <p>
            {note ??
              `Every card is borrowed from users above your ${Math.round(threshold * 100)}% match threshold, then diversified with MMR.`}
          </p>
        </div>
        <div className="route-stats">
          <span>best {Math.round(best * 100)}%</span>
        </div>
      </div>
    );
  }

  if (branch === "mixed") {
    return (
      <div className="route-banner mix">
        <div className="route-icon">🔀</div>
        <div>
          <strong>Borrowing + generating</strong>
          <p>
            {note ??
              `${qualified} neighbor${qualified === 1 ? "" : "s"} clear x; the generator fills the rest of the page.`}
          </p>
        </div>
        <div className="route-stats">
          <span>{generated} generated</span>
          <span>best {Math.round(best * 100)}%</span>
        </div>
      </div>
    );
  }

  return (
    <div className="route-banner gen">
      <div className="route-icon">✨</div>
      <div>
        <strong>Cold start: generating from your profile</strong>
        <p>
          {note ??
            `No user clears the ${Math.round(threshold * 100)}% match threshold (best is ${Math.round(
              best * 100,
            )}%). Instead of showing nothing, Simmer composes content from your interests.`}
        </p>
      </div>
      <div className="route-stats">
        <span>{generated} generated</span>
        <span>best {Math.round(best * 100)}%</span>
      </div>
    </div>
  );
}
