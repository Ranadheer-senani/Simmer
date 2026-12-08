import type { BootstrapResponse, FeedResponse, Filters, Interest, Mode } from "../types";
import { initials } from "../api";
import { DebugPanel } from "./DebugPanel";
import { FiltersPanel } from "./FiltersPanel";
import { TagPicker } from "./TagPicker";

interface Props {
  boot: BootstrapResponse;
  feed: FeedResponse | null;
  userId: string;
  threshold: number;
  mode: Mode;
  synthesis: boolean;
  filters: Filters;
  refreshing: boolean;
  onUser: (id: string) => void;
  onThreshold: (value: number) => void;
  onMode: (mode: Mode) => void;
  onSynthesis: (value: boolean) => void;
  onFilters: (filters: Filters) => void;
  onToggleTag: (tag: string) => void;
  onCreate: () => void;
  onSaved: () => void;
  onCommunity: () => void;
  onUpload: () => void;
  onRefresh: () => void;
  onReset: () => void;
  onLogout: () => void;
}

const MODES: { id: Mode; label: string; hint: string }[] = [
  { id: "cf", label: "Neighbors", hint: "Pure collaborative filtering, even below x" },
  { id: "hybrid", label: "Hybrid", hint: "Neighbors above x, generated fill" },
  { id: "gen", label: "Generated", hint: "Ignore neighbors; compose from profile" },
];

export function Sidebar({
  boot,
  feed,
  userId,
  threshold,
  mode,
  synthesis,
  filters,
  refreshing,
  onUser,
  onThreshold,
  onMode,
  onSynthesis,
  onFilters,
  onToggleTag,
  onCreate,
  onSaved,
  onCommunity,
  onUpload,
  onRefresh,
  onReset,
  onLogout,
}: Props) {
  const presets = boot.users.filter((u) => boot.presets.includes(u.id));
  const community = boot.users.filter((u) => !boot.presets.includes(u.id));
  const interests: Interest[] = feed?.interests ?? [];
  const profile = feed?.user ?? boot.users.find((u) => u.id === userId);

  return (
    <aside className="sidebar">
      <div className="panel profile-panel">
        <div className="panel-title-row">
          <span className="panel-title">Signed in</span>
          <button type="button" className="link-button" onClick={onLogout}>
            Sign out
          </button>
        </div>
        <select className="user-select" value={userId} onChange={(event) => onUser(event.target.value)}>
          <optgroup label="Demo profiles">
            {presets.map((user) => (
              <option key={user.id} value={user.id}>
                {user.name}
              </option>
            ))}
          </optgroup>
          <optgroup label="Community">
            {community.map((user) => (
              <option key={user.id} value={user.id}>
                {user.name}
              </option>
            ))}
          </optgroup>
        </select>

        {profile && (
          <div className="profile">
            <div className="avatar big">{initials(profile.name)}</div>
            <div className="profile-text">
              <div className="profile-name">{profile.name}</div>
              <div className="profile-bio">{profile.bio}</div>
              <div className="profile-stats">
                {profile.interestCount} interest{profile.interestCount === 1 ? "" : "s"} ·{" "}
                {profile.likeCount} save{profile.likeCount === 1 ? "" : "s"}
              </div>
            </div>
          </div>
        )}

        <div className="profile-actions">
          <button type="button" className="ghost" onClick={onCreate}>
            + New profile
          </button>
          <button type="button" className="ghost" onClick={onReset} title="Re-seed the demo corpus">
            Reset demo
          </button>
        </div>

        <div className="profile-actions">
          <button type="button" className="ghost" onClick={onUpload}>
            ⬆ Share recipe
          </button>
          <button type="button" className="ghost" onClick={onCommunity}>
            🍲 Community
          </button>
        </div>

        <button type="button" className="ghost saved-btn" onClick={onSaved}>
          ♥ Saved · {profile?.likeCount ?? 0}
        </button>
      </div>

      <FiltersPanel meta={boot.filters} filters={filters} onChange={onFilters} />

      <div className="panel">
        <div className="panel-title-row">
          <span className="panel-title">Match threshold x</span>
          <span className="threshold-value">{Math.round(threshold * 100)}%</span>
        </div>
        <input
          className="range"
          type="range"
          min={0.1}
          max={0.9}
          step={0.01}
          value={threshold}
          onChange={(event) => onThreshold(Number(event.target.value))}
          aria-label="Neighbor match threshold"
          style={{
            background: `linear-gradient(to right, var(--accent) 0%, var(--accent) ${
              ((threshold - 0.1) / 0.8) * 100
            }%, var(--line) ${((threshold - 0.1) / 0.8) * 100}%, var(--line) 100%)`,
          }}
        />
        <div className="range-labels">
          <span>10%</span>
          <span>90%</span>
        </div>
        <p className="panel-help">
          A neighbor must share at least this much of your interest vector. If nobody clears it,
          the feed is generated from your profile instead.
        </p>
      </div>

      <div className="panel">
        <div className="panel-title">Feed source</div>
        <div className="segmented" role="group" aria-label="Recommendation mode">
          {MODES.map((item) => (
            <button
              key={item.id}
              type="button"
              className={mode === item.id ? "active" : ""}
              onClick={() => onMode(item.id)}
              title={item.hint}
            >
              {item.label}
            </button>
          ))}
        </div>
        <label className="check">
          <input
            type="checkbox"
            checked={synthesis}
            onChange={(event) => onSynthesis(event.target.checked)}
          />
          <span>
            <strong>Collaborative synthesis</strong>
            <small>One card composed from you + your top two neighbors.</small>
          </span>
        </label>
        <button type="button" className="refresh" onClick={onRefresh} disabled={refreshing}>
          {refreshing ? "Building feed…" : "↻ Refresh feed"}
        </button>
      </div>

      <div className="panel">
        <div className="panel-title-row">
          <span className="panel-title">Interests</span>
          <span className="muted-small">{interests.length} selected</span>
        </div>
        <TagPicker tags={boot.tags} interests={interests} onToggle={onToggleTag} />
      </div>

      {feed?.debug && <DebugPanel debug={feed.debug} />}

      <div className="panel stats-panel">
        <div className="panel-title">Corpus</div>
        <div className="mini-stats">
          <div>
            <strong>{boot.stats.recipes}</strong>
            <span>recipes</span>
          </div>
          <div>
            <strong>{boot.stats.users}</strong>
            <span>users</span>
          </div>
          <div>
            <strong>{boot.stats.uploaded}</strong>
            <span>uploads</span>
          </div>
          <div>
            <strong>{boot.stats.tags}</strong>
            <span>tags</span>
          </div>
        </div>
      </div>
    </aside>
  );
}
