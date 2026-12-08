import type { Metrics } from "../types";
import { pct } from "../api";

export function MetricsStrip({ metrics }: { metrics: Metrics }) {
  return (
    <div className="metrics">
      <Metric
        label="Cold-start rate"
        value={pct(metrics.fallbackRate)}
        hint="Share of all users whose best neighbor falls below x"
        tone={metrics.fallbackRate > 0.5 ? "warn" : "ok"}
      />
      <Metric
        label="Avg best match"
        value={pct(metrics.avgBestSim)}
        hint="Mean best-neighbor similarity across the whole user base"
      />
      <Metric
        label="Your neighbors"
        value={String(metrics.qualifiedNeighbors)}
        hint="Users clearing x for the active profile"
      />
      <Metric
        label="Your best match"
        value={pct(metrics.bestSim)}
        hint="Closest user to the active profile"
      />
      <Metric
        label="Catalog coverage"
        value={pct(metrics.coverage)}
        hint="Fraction of taxonomy tags present in the corpus"
      />
      <Metric
        label="Generated items"
        value={String(metrics.generatedCount)}
        hint="Recipes written back into the pool by the generator"
      />
    </div>
  );
}

function Metric({
  label,
  value,
  hint,
  tone,
}: {
  label: string;
  value: string;
  hint: string;
  tone?: "ok" | "warn";
}) {
  return (
    <div className={`metric ${tone ?? ""}`} title={hint}>
      <span className="metric-label">{label}</span>
      <strong className="metric-value">{value}</strong>
    </div>
  );
}
