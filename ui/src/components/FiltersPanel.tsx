import type { Filters, FilterMeta } from "../types";
import { activeFilterCount } from "../types";

interface Props {
  meta: FilterMeta;
  filters: Filters;
  onChange: (next: Filters) => void;
}

export function FiltersPanel({ meta, filters, onChange }: Props) {
  const set = <K extends keyof Filters>(key: K, value: Filters[K]) =>
    onChange({ ...filters, [key]: value });
  const active = activeFilterCount(filters);

  return (
    <div className="panel filters-panel">
      <div className="panel-title-row">
        <span className="panel-title">Feed filters</span>
        <span className="muted-small">
          {active === 0 ? "none" : `${active} active`}
        </span>
      </div>

      <div className="filter-label">Diet</div>
      <div className="filter-chips">
        {meta.diets.map((option) => {
          const selected =
            option.id === "any" ? !filters.diet || filters.diet === "any" : filters.diet === option.id;
          return (
            <button
              key={option.id}
              type="button"
              className={`filter-chip ${selected ? "active" : ""}`}
              onClick={() => set("diet", option.id === "any" ? "" : option.id)}
              aria-pressed={selected}
            >
              <span aria-hidden>{option.emoji}</span> {option.label}
            </button>
          );
        })}
      </div>

      <div className="filter-label">Preferences</div>
      <div className="filter-chips">
        <ToggleChip
          label="Gluten free"
          emoji="🌾"
          value={filters.glutenFree}
          onChange={(v) => set("glutenFree", v)}
        />
        <ToggleChip
          label="Dairy free"
          emoji="🥛"
          value={filters.dairyFree}
          onChange={(v) => set("dairyFree", v)}
        />
        <ToggleChip
          label="Low carb"
          emoji="🥑"
          value={filters.lowCarb}
          onChange={(v) => set("lowCarb", v)}
        />
        <ToggleChip
          label="High protein"
          emoji="💪"
          value={filters.highProtein}
          onChange={(v) => set("highProtein", v)}
        />
      </div>

      <RangeRow
        label="Max time"
        value={filters.maxTime}
        max={meta.bounds.time}
        step={5}
        suffix=" min"
        onChange={(v) => set("maxTime", v)}
      />
      <RangeRow
        label="Max calories"
        value={filters.maxKcal}
        max={meta.bounds.kcal}
        step={25}
        suffix=" kcal"
        onChange={(v) => set("maxKcal", v)}
      />
      <RangeRow
        label="Min protein"
        value={filters.minProtein}
        max={meta.bounds.protein}
        step={5}
        suffix=" g"
        onChange={(v) => set("minProtein", v)}
      />
      <RangeRow
        label="Max carbs"
        value={filters.maxCarbs}
        max={meta.bounds.carbs}
        step={10}
        suffix=" g"
        onChange={(v) => set("maxCarbs", v)}
      />
      <RangeRow
        label="Max fat"
        value={filters.maxFat}
        max={meta.bounds.fat}
        step={5}
        suffix=" g"
        onChange={(v) => set("maxFat", v)}
      />

      <div className="filter-selects">
        <label className="field compact">
          <span>Dish</span>
          <select
            value={filters.dish}
            onChange={(event) => set("dish", event.target.value)}
          >
            <option value="">Any dish</option>
            {meta.dishes.map((dish) => (
              <option key={dish.id} value={dish.id}>
                {dish.label}
              </option>
            ))}
          </select>
        </label>
        <label className="field compact">
          <span>Technique</span>
          <select
            value={filters.technique}
            onChange={(event) => set("technique", event.target.value)}
          >
            <option value="">Any technique</option>
            {meta.techniques.map((tech) => (
              <option key={tech.id} value={tech.id}>
                {tech.label}
              </option>
            ))}
          </select>
        </label>
      </div>

      <button
        type="button"
        className="ghost clear-filters"
        onClick={() =>
          onChange({
            diet: "",
            glutenFree: false,
            dairyFree: false,
            lowCarb: false,
            highProtein: false,
            maxTime: 0,
            maxKcal: 0,
            minProtein: 0,
            maxCarbs: 0,
            maxFat: 0,
            dish: "",
            technique: "",
          })
        }
        disabled={active === 0}
      >
        Clear filters
      </button>
    </div>
  );
}

function ToggleChip({
  label,
  emoji,
  value,
  onChange,
}: {
  label: string;
  emoji: string;
  value: boolean;
  onChange: (value: boolean) => void;
}) {
  return (
    <button
      type="button"
      className={`filter-chip ${value ? "active" : ""}`}
      onClick={() => onChange(!value)}
      aria-pressed={value}
    >
      <span aria-hidden>{emoji}</span> {label}
    </button>
  );
}

function RangeRow({
  label,
  value,
  max,
  step,
  suffix,
  onChange,
}: {
  label: string;
  value: number;
  max: number;
  step: number;
  suffix: string;
  onChange: (value: number) => void;
}) {
  const progress = max > 0 ? (value / max) * 100 : 0;
  return (
    <div className="filter-range">
      <div className="filter-range-head">
        <span>{label}</span>
        <strong>{value === 0 ? "Any" : `${value}${suffix}`}</strong>
      </div>
      <input
        className="range small"
        type="range"
        min={0}
        max={max}
        step={step}
        value={value}
        onChange={(event) => onChange(Number(event.target.value))}
        aria-label={label}
        style={{
          background: `linear-gradient(to right, var(--accent) 0%, var(--accent) ${progress}%, var(--line) ${progress}%, var(--line) 100%)`,
        }}
      />
    </div>
  );
}
