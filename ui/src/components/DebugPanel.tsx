import type { FeedDebug, NeighborInfo } from "../types";
import { initials, pct } from "../api";

interface Props {
  debug: FeedDebug;
}

const BRANCH: Record<string, { label: string; className: string }> = {
  collaborative: { label: "Collaborative path", className: "good" },
  mixed: { label: "Hybrid path", className: "mix" },
  generative: { label: "Generative path", className: "gen" },
};

export function DebugPanel({ debug }: Props) {
  const branch = BRANCH[debug.branch] ?? { label: debug.branch, className: "mix" };
  const maxCount = Math.max(1, ...debug.histogram.map((b) => b.count));
  const below = debug.top.filter((neighbor) => neighbor.sim < debug.threshold);

  return (
    <details className="panel debug" open>
      <summary>
        <span className={`dot ${branch.className}`} />
        Router debug
        <span className="summary-branch">{branch.label}</span>
      </summary>

      <div className="branch-note">{debug.note}</div>

      <div className="gauge">
        <div className="gauge-head">
          <span>Best neighbor match</span>
          <strong>{pct(debug.bestSim, 1)}</strong>
        </div>
        <div className="gauge-track">
          <div className="gauge-fill" style={{ width: `${Math.min(100, debug.bestSim * 100)}%` }} />
          <div className="gauge-marker" style={{ left: `${debug.threshold * 100}%` }} />
        </div>
        <div className="gauge-foot">
          <span>0%</span>
          <span>threshold x = {pct(debug.threshold)}</span>
          <span>100%</span>
        </div>
      </div>

      <div className="debug-grid">
        <div>
          <strong>{debug.qualifiedCount}</strong>
          <span>neighbors clear x</span>
        </div>
        <div>
          <strong>{debug.generatedCount}</strong>
          <span>generated cards</span>
        </div>
        <div>
          <strong>{debug.genMs.toFixed(1)} ms</strong>
          <span>generation time</span>
        </div>
        <div>
          <strong>{debug.totalMs.toFixed(1)} ms</strong>
          <span>whole feed</span>
        </div>
      </div>

      <div className="debug-section">
        <h4>Above threshold</h4>
        {debug.qualified.length === 0 && (
          <p className="empty-note">
            Nobody clears x. This is the cold-start case the generative branch exists for.
          </p>
        )}
        <div className="neighbor-list">
          {debug.qualified.map((neighbor) => (
            <NeighborRow key={neighbor.id} neighbor={neighbor} threshold={debug.threshold} />
          ))}
        </div>
      </div>

      <div className="debug-section">
        <h4>Closest users below threshold</h4>
        <div className="neighbor-list">
          {below.slice(0, 4).map((neighbor) => (
            <NeighborRow key={neighbor.id} neighbor={neighbor} threshold={debug.threshold} muted />
          ))}
        </div>
      </div>

      <div className="debug-section">
        <h4>Similarity distribution</h4>
        <div className="histogram" aria-label="Distribution of user similarity to the active profile">
          {debug.histogram.map((bucket, index) => (
            <div key={bucket.label} className="hist-col" title={`${bucket.label}: ${bucket.count} users`}>
              <div
                className={`hist-bar ${index * 10 >= debug.threshold * 100 ? "over" : ""}`}
                style={{ height: `${Math.max(2, (bucket.count / maxCount) * 54)}px` }}
              />
              {index % 2 === 0 && <span>{index * 10}</span>}
            </div>
          ))}
        </div>
        <div className="hist-caption">
          similarity % buckets across {debug.totalUsers - 1} other users
        </div>
      </div>
    </details>
  );
}

function NeighborRow({
  neighbor,
  threshold,
  muted,
}: {
  neighbor: NeighborInfo;
  threshold: number;
  muted?: boolean;
}) {
  return (
    <div className={`neighbor ${muted ? "muted" : ""}`}>
      <span className="avatar">{initials(neighbor.name)}</span>
      <div className="neighbor-main">
        <div className="neighbor-top">
          <span className="neighbor-name">{neighbor.name}</span>
          <span className={`neighbor-sim ${neighbor.sim >= threshold ? "over" : ""}`}>
            {pct(neighbor.sim)}
          </span>
        </div>
        <div className="neighbor-track">
          <span style={{ width: `${Math.min(100, neighbor.sim * 100)}%` }} />
        </div>
        {neighbor.shared.length > 0 && (
          <div className="shared">{neighbor.shared.slice(0, 3).join(" · ")}</div>
        )}
      </div>
    </div>
  );
}
