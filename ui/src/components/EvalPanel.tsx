import { useState } from "react";
import { api, pct } from "../api";
import type { EvalReport, SweepPoint } from "../types";

const MODE_LABEL: Record<string, string> = {
  cf: "Pure CF",
  hybrid: "Hybrid",
  gen: "Generated",
};

interface Props {
  threshold: number;
}

export function EvalPanel({ threshold }: Props) {
  const [report, setReport] = useState<EvalReport | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const run = async () => {
    setLoading(true);
    setError(null);
    try {
      setReport(await api.eval(threshold, 10));
    } catch (err) {
      setError(err instanceof Error ? err.message : "Evaluation failed");
    } finally {
      setLoading(false);
    }
  };

  return (
    <section className="eval panel">
      <div className="eval-head">
        <div>
          <div className="eyebrow">Offline evaluation</div>
          <h2>Does the fallback actually help?</h2>
          <p>
            Hold out 20% of every user&apos;s likes, then compare pure collaborative filtering,
            the hybrid router, and pure generation. Generated cards are new items, so they cannot
            match a held-out like — retrieval and generation quality are measured separately.
          </p>
        </div>
        <button type="button" className="cta" onClick={run} disabled={loading}>
          {loading ? "Running…" : report ? "Re-run evaluation" : "Run evaluation"}
        </button>
      </div>

      {error && <div className="error-banner">{error}</div>}

      {!report && !loading && (
        <div className="eval-placeholder">
          <span>200 users</span>
          <span>560 seed recipes</span>
          <span>10 cards per user</span>
          <span>9 threshold points</span>
          <span>runs in a few seconds</span>
        </div>
      )}

      {loading && <div className="eval-loading">Scoring every user at every threshold…</div>}

      {report && (
        <div className="eval-results">
          <div className="eval-meta">
            <span>
              <strong>{report.users}</strong> users
            </span>
            <span>
              <strong>{report.holdoutLikes}</strong> held-out likes
            </span>
            <span>
              <strong>{report.threshold.toFixed(2)}</strong> threshold
            </span>
            <span>
              <strong>{report.elapsedMs.toFixed(0)} ms</strong> wall clock
            </span>
          </div>

          <div className="table-block">
            <h3>Retrieval · can the feed recover held-out likes?</h3>
            <div className="table-scroll">
              <table>
                <thead>
                  <tr>
                    <th>Mode</th>
                    <th>P@10</th>
                    <th>R@10</th>
                    <th>NDCG@10</th>
                    <th>Hit rate</th>
                    <th>Coverage</th>
                  </tr>
                </thead>
                <tbody>
                  {report.retrieval.map((row) => (
                    <tr key={row.mode} className={row.mode === "hybrid" ? "highlight" : ""}>
                      <td>
                        <span className={`mode-dot ${row.mode}`} />
                        {MODE_LABEL[row.mode] ?? row.mode}
                      </td>
                      <td>{pct(row.precision, 1)}</td>
                      <td>{pct(row.recall, 1)}</td>
                      <td>{pct(row.ndcg, 1)}</td>
                      <td>{pct(row.hitRate, 1)}</td>
                      <td>{pct(row.coverage, 1)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            <p className="table-note">
              Pure generation reports 0 retrieval by definition — it creates new items rather than
              re-ranking saved ones. That is the trade-off, not a bug.
            </p>
          </div>

          <div className="table-block">
            <h3>Generation quality · is the fallback content any good?</h3>
            <div className="table-scroll">
              <table>
                <thead>
                  <tr>
                    <th>Mode</th>
                    <th>Diet validity</th>
                    <th>Profile relevance</th>
                    <th>Diversity</th>
                    <th>Duplicates</th>
                    <th>Avg tags</th>
                  </tr>
                </thead>
                <tbody>
                  {report.generation.map((row) => (
                    <tr key={row.mode} className={row.mode === "hybrid" ? "highlight" : ""}>
                      <td>
                        <span className={`mode-dot ${row.mode}`} />
                        {MODE_LABEL[row.mode] ?? row.mode}
                      </td>
                      <td>{pct(row.validity, 1)}</td>
                      <td>{pct(row.relevance, 1)}</td>
                      <td>{pct(row.diversity, 1)}</td>
                      <td>{pct(row.duplicates, 1)}</td>
                      <td>{row.avgTags.toFixed(1)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            <p className="table-note">
              Pure CF inherits whatever diet the seed recipe happened to have. The generator filters
              ingredients first, which is why its diet validity is near 100%.
            </p>
          </div>

          <div className="sweep-block">
            <h3>Threshold sweep · why x matters</h3>
            <SweepChart points={report.sweep} current={report.threshold} />
            <div className="legend">
              <span>
                <i className="line accent" /> Hybrid NDCG@10
              </span>
              <span>
                <i className="line gold" /> Cold-start rate
              </span>
              <span>
                <i className="line dashed" /> Current x
              </span>
            </div>
          </div>

          <ul className="eval-notes">
            {report.notes.map((note) => (
              <li key={note}>{note}</li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}

function SweepChart({ points, current }: { points: SweepPoint[]; current: number }) {
  const width = 680;
  const height = 260;
  const left = 44;
  const right = 18;
  const top = 18;
  const bottom = 36;
  const innerW = width - left - right;
  const innerH = height - top - bottom;
  const x = (threshold: number) => left + ((threshold - 0.1) / 0.8) * innerW;
  const y = (value: number) => top + (1 - value) * innerH;
  const path = (key: "ndcg" | "fallbackRate") =>
    points
      .map((point, index) => `${index === 0 ? "M" : "L"} ${x(point.threshold).toFixed(1)} ${y(point[key]).toFixed(1)}`)
      .join(" ");

  return (
    <svg className="sweep-chart" viewBox={`0 0 ${width} ${height}`} role="img" aria-label="Threshold sweep chart">
      {[0, 0.25, 0.5, 0.75, 1].map((value) => (
        <g key={value}>
          <line x1={left} y1={y(value)} x2={width - right} y2={y(value)} className="gridline" />
          <text x={left - 8} y={y(value) + 4} textAnchor="end" className="axis-label">
            {Math.round(value * 100)}
          </text>
        </g>
      ))}
      {points.map((point) => (
        <text key={point.threshold} x={x(point.threshold)} y={height - 14} textAnchor="middle" className="axis-label">
          {point.threshold.toFixed(1)}
        </text>
      ))}
      <line x1={left} y1={top} x2={left} y2={height - bottom} className="axis" />
      <line x1={left} y1={height - bottom} x2={width - right} y2={height - bottom} className="axis" />
      <line x1={x(current)} y1={top} x2={x(current)} y2={height - bottom} className="current-line" />
      <path d={path("fallbackRate")} className="chart-line gold" />
      <path d={path("ndcg")} className="chart-line accent" />
      {points.map((point) => (
        <g key={`dot-${point.threshold}`}>
          <circle cx={x(point.threshold)} cy={y(point.fallbackRate)} r="3.4" className="dot gold" />
          <circle cx={x(point.threshold)} cy={y(point.ndcg)} r="3.4" className="dot accent" />
          <title>
            {`x=${point.threshold.toFixed(1)} · NDCG ${pct(point.ndcg, 1)} · cold start ${pct(
              point.fallbackRate,
              1,
            )}`}
          </title>
        </g>
      ))}
      <text x={left} y={top - 4} className="axis-title">
            score
      </text>
    </svg>
  );
}
