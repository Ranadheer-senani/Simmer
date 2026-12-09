import { useEffect, useMemo, useRef, useState } from "react";
import { api, setToken } from "./api";
import type {
  BootstrapResponse,
  FeedCard,
  FeedResponse,
  Filters,
  Interest,
  Mode,
  Recipe,
  SavedResponse,
  SessionResponse,
  UploadDraft,
} from "./types";
import { emptyFilters, activeFilterCount } from "./types";
import { CommunityModal } from "./components/CommunityModal";
import { CreateUserModal } from "./components/CreateUserModal";
import { EvalPanel } from "./components/EvalPanel";
import { LoginScreen } from "./components/LoginScreen";
import { MetricsStrip } from "./components/MetricsStrip";
import { RecipeCard } from "./components/RecipeCard";
import { RecipeModal } from "./components/RecipeModal";
import { SavedModal } from "./components/SavedModal";
import { Sidebar } from "./components/Sidebar";
import { UploadModal } from "./components/UploadModal";

const SESSION_KEY = "simmer.session";

function loadStoredSession(): { token: string; userId: string } | null {
  try {
    const raw = localStorage.getItem(SESSION_KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as { token?: string; userId?: string };
    if (parsed.token && parsed.userId) {
      return { token: parsed.token, userId: parsed.userId };
    }
  } catch {
    /* ignore corrupt storage */
  }
  return null;
}

function storeSession(session: SessionResponse | null) {
  try {
    if (session) {
      localStorage.setItem(
        SESSION_KEY,
        JSON.stringify({ token: session.token, userId: session.user.id }),
      );
    } else {
      localStorage.removeItem(SESSION_KEY);
    }
  } catch {
    /* storage unavailable */
  }
}

function sharedCard(recipe: Recipe, text = "Shared by a Simmer cook."): FeedCard {
  return {
    recipe,
    reason: { kind: "popular", text },
    score: 0,
    sources: [],
    liked: false,
  };
}

export default function App() {
  const [boot, setBoot] = useState<BootstrapResponse | null>(null);
  const [session, setSession] = useState<SessionResponse | null>(null);
  const [authReady, setAuthReady] = useState(false);
  const [userId, setUserId] = useState("");
  const [threshold, setThreshold] = useState(0.45);
  const [mode, setMode] = useState<Mode>("hybrid");
  const [synthesis, setSynthesis] = useState(true);
  const [filters, setFilters] = useState<Filters>(() => emptyFilters());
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
  const [showUpload, setShowUpload] = useState(false);
  const [showCommunity, setShowCommunity] = useState(false);
  const [community, setCommunity] = useState<Recipe[]>([]);
  const [communityLoading, setCommunityLoading] = useState(false);
  const [communityError, setCommunityError] = useState<string | null>(null);

  const requestId = useRef(0);
  const pendingInterests = useRef<Interest[] | null>(null);
  const saveTimer = useRef<number | undefined>(undefined);

  const filterKey = useMemo(() => JSON.stringify(filters), [filters]);

  useEffect(() => {
    let cancelled = false;
    api
      .bootstrap()
      .then((data) => {
        if (cancelled) return;
        setBoot(data);
        setThreshold(data.defaults.threshold);
        setMode((data.defaults.mode as Mode) ?? "hybrid");
        setSynthesis(data.defaults.synthesis);

        const stored = loadStoredSession();
        if (!stored) {
          setAuthReady(true);
          setBooting(false);
          return;
        }
        setToken(stored.token);
        api
          .me()
          .then((me) => {
            if (cancelled) return;
            setSession(me);
            setUserId(me.user.id);
            storeSession(me);
          })
          .catch(() => {
            setToken(null);
            storeSession(null);
          })
          .finally(() => {
            if (cancelled) return;
            setAuthReady(true);
            setBooting(false);
          });
      })
      .catch((err) => {
        if (cancelled) return;
        setError(err instanceof Error ? err.message : "Could not reach the engine");
        setAuthReady(true);
        setBooting(false);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    if (!userId || !session) return;
    const timer = window.setTimeout(() => {
      const id = ++requestId.current;
      setLoading(true);
      api
        .feed(userId, { threshold, mode, seed, synthesis, filters })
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
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [userId, session, threshold, mode, seed, synthesis, filterKey]);

  useEffect(() => {
    if (!showCommunity) return;
    let cancelled = false;
    setCommunityLoading(true);
    setCommunityError(null);
    api
      .community(filters, 48)
      .then((recipes) => {
        if (!cancelled) setCommunity(recipes);
      })
      .catch((err) => {
        if (!cancelled) {
          setCommunityError(
            err instanceof Error ? err.message : "Could not load the community kitchen",
          );
        }
      })
      .finally(() => {
        if (!cancelled) setCommunityLoading(false);
      });
    return () => {
      cancelled = true;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [showCommunity, filterKey]);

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

  const refreshBoot = async () => {
    const fresh = await api.bootstrap();
    setBoot(fresh);
    return fresh;
  };

  const applySession = (next: SessionResponse) => {
    setToken(next.token);
    storeSession(next);
    setSession(next);
    setUserId(next.user.id);
  };

  const login = async (identifier: string, interests: Interest[] = []) => {
    const next = await api.login(identifier, interests);
    applySession(next);
    await refreshBoot();
    pendingInterests.current = null;
    setSelected(null);
    setShowCreate(false);
    setShowSaved(false);
    setSaved(null);
    setFeed(null);
    setSeed((value) => value + 1);
  };

  const logout = async () => {
    try {
      await api.logout();
    } catch {
      /* token may already be gone */
    }
    setToken(null);
    storeSession(null);
    setSession(null);
    setUserId("");
    setFeed(null);
    setSelected(null);
    setShowSaved(false);
    setShowUpload(false);
    setShowCommunity(false);
    pendingInterests.current = null;
    if (saveTimer.current) window.clearTimeout(saveTimer.current);
  };

  const switchUser = async (id: string) => {
    if (id === userId) return;
    if (saveTimer.current) window.clearTimeout(saveTimer.current);
    saveTimer.current = undefined;
    pendingInterests.current = null;
    try {
      const next = await api.login(id);
      applySession(next);
      setShowSaved(false);
      setSelected(null);
      setFeed(null);
      setSeed((value) => value + 1);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Could not switch profile");
    }
  };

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
    await login(name, interests);
  };

  const upload = async (draft: UploadDraft) => {
    const response = await api.upload(userId, draft);
    await refreshBoot();
    setShowUpload(false);
    setSeed((value) => value + 1);
    setSelected(
      sharedCard(
        response.recipe,
        `Shared by you · ${response.analysis.dishType} · ${response.analysis.macros.kcal} kcal`,
      ),
    );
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
      setFilters(emptyFilters());
      const preferred = fresh.presets[0] ?? fresh.users[0]?.id;
      if (preferred) {
        const next = await api.login(preferred);
        applySession(next);
      }
      setSeed((value) => value + 1);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Could not reset the demo");
    }
  };

  if (booting || !authReady) {
    return (
      <div className="app boot">
        <div className="boot-mark">
          Simmer<span>.</span>
        </div>
        <p>Seeding 200 users and 500+ recipes…</p>
      </div>
    );
  }

  if (!boot) {
    return (
      <div className="app boot">
        <div className="boot-mark">
          Simmer<span>.</span>
        </div>
        <p className="error-text">{error ?? "Engine unavailable."}</p>
        <p className="boot-help">
          Start the Rust server with <code>cargo run -p simmer-server</code>.
        </p>
      </div>
    );
  }

  if (!session) {
    return <LoginScreen boot={boot} onLogin={login} />;
  }

  const debug = feed?.debug;
  const branch = debug?.branch ?? "generative";
  const activeFilters = activeFilterCount(filters);

  return (
    <div className="app">
      <header className="topbar">
        <div className="brand">
          <div className="logo">
            Simmer<span>.</span>
          </div>
          <div className="tagline">collaborative filtering, with a generative safety net</div>
        </div>
        <div className="topbar-right">
          <span className="pill">{boot.stats.users} users</span>
          <span className="pill">{boot.stats.recipes} recipes</span>
          <span className="pill">{boot.stats.uploaded} uploads</span>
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
          filters={filters}
          refreshing={loading}
          onUser={switchUser}
          onThreshold={setThreshold}
          onMode={setMode}
          onSynthesis={setSynthesis}
          onFilters={setFilters}
          onToggleTag={toggleTag}
          onCreate={() => setShowCreate(true)}
          onSaved={() => setShowSaved(true)}
          onCommunity={() => setShowCommunity(true)}
          onUpload={() => setShowUpload(true)}
          onRefresh={() => setSeed((value) => value + 1)}
          onReset={resetDemo}
          onLogout={logout}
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
                      mode === "cf"
                        ? "neighbors only"
                        : mode === "gen"
                          ? "generated only"
                          : "hybrid"
                    }${activeFilters > 0 ? ` · ${activeFilters} filter${activeFilters === 1 ? "" : "s"} active` : ""}${
                      (debug?.relaxedCount ?? 0) > 0
                        ? ` · ${debug?.relaxedCount} near match${debug?.relaxedCount === 1 ? "" : "es"}`
                        : ""
                    }`
                  : "Loading your feed…"}
              </p>
            </div>
            <div className="feed-actions">
              <button type="button" className="ghost small" onClick={() => setShowUpload(true)}>
                ⬆ Share recipe
              </button>
              <button
                type="button"
                className="refresh small"
                onClick={() => setSeed((value) => value + 1)}
                disabled={loading}
              >
                {loading ? "…" : "↻ New page"}
              </button>
            </div>
          </div>

          {activeFilters > 0 && (
            <div className="filter-strip">
              <span className="filter-strip-label">Filtering for</span>
              <FilterSummary filters={filters} boot={boot} />
              <button type="button" className="link-button" onClick={() => setFilters(emptyFilters())}>
                clear
              </button>
            </div>
          )}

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
              Filters constrain both borrowed and generated cards, and every recipe is analysed for
              dish type, technique, diet and per-serving macros.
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

      {showCommunity && (
        <CommunityModal
          recipes={community}
          loading={communityLoading}
          error={communityError}
          userNames={userNames}
          onClose={() => setShowCommunity(false)}
          onOpen={(recipe) => {
            setShowCommunity(false);
            setSelected(
              sharedCard(
                recipe,
                recipe.origin === "uploaded"
                  ? `Shared by ${userNames[recipe.author] ?? "a cook"}.`
                  : "Community recipe from the seeded corpus.",
              ),
            );
          }}
        />
      )}

      {showUpload && (
        <UploadModal
          tags={boot.tags}
          onClose={() => setShowUpload(false)}
          onUpload={upload}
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

function FilterSummary({ filters, boot }: { filters: Filters; boot: BootstrapResponse }) {
  const chips: string[] = [];
  if (filters.diet && filters.diet !== "any") {
    const diet = boot.filters.diets.find((d) => d.id === filters.diet);
    chips.push(diet?.label ?? filters.diet);
  }
  if (filters.glutenFree) chips.push("gluten free");
  if (filters.dairyFree) chips.push("dairy free");
  if (filters.lowCarb) chips.push("low carb");
  if (filters.highProtein) chips.push("high protein");
  if (filters.maxTime > 0) chips.push(`≤ ${filters.maxTime} min`);
  if (filters.maxKcal > 0) chips.push(`≤ ${filters.maxKcal} kcal`);
  if (filters.minProtein > 0) chips.push(`≥ ${filters.minProtein} g protein`);
  if (filters.maxCarbs > 0) chips.push(`≤ ${filters.maxCarbs} g carbs`);
  if (filters.maxFat > 0) chips.push(`≤ ${filters.maxFat} g fat`);
  if (filters.dish) {
    chips.push(boot.filters.dishes.find((d) => d.id === filters.dish)?.label ?? filters.dish);
  }
  if (filters.technique) {
    chips.push(
      boot.filters.techniques.find((t) => t.id === filters.technique)?.label ?? filters.technique,
    );
  }
  return (
    <>
      {chips.map((chip) => (
        <span key={chip} className="filter-tag">
          {chip}
        </span>
      ))}
    </>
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
