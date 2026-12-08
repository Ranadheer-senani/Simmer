import { useEffect, useMemo, useState } from "react";
import { api } from "../api";
import type { Analysis, TagInfo, UploadDraft } from "../types";
import { prettyTag } from "./RecipeCard";

interface Props {
  tags: TagInfo[];
  onClose: () => void;
  onUpload: (draft: UploadDraft) => Promise<void>;
}

const DIETS = ["vegan", "vegetarian", "pescatarian", "gluten-free", "dairy-free"];

export function UploadModal({ tags, onClose, onUpload }: Props) {
  const [title, setTitle] = useState("");
  const [blurb, setBlurb] = useState("");
  const [cuisine, setCuisine] = useState("fusion");
  const [servings, setServings] = useState(2);
  const [timeMin, setTimeMin] = useState(30);
  const [ingredientsText, setIngredientsText] = useState("");
  const [stepsText, setStepsText] = useState("");
  const [diet, setDiet] = useState<string[]>([]);
  const [analysis, setAnalysis] = useState<Analysis | null>(null);
  const [analyzing, setAnalyzing] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const cuisines = useMemo(
    () => tags.filter((tag) => tag.group === "cuisine"),
    [tags],
  );

  const splitLines = (text: string) =>
    text
      .split("\n")
      .map((line) => line.trim())
      .filter(Boolean);

  const draft: UploadDraft = useMemo(
    () => ({
      title: title.trim(),
      blurb: blurb.trim(),
      cuisine,
      servings,
      timeMin,
      ingredients: splitLines(ingredientsText),
      steps: splitLines(stepsText),
      diet,
      tags: [],
    }),
    [title, blurb, cuisine, servings, timeMin, ingredientsText, stepsText, diet],
  );

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  useEffect(() => {
    if (draft.ingredients.length === 0) {
      setAnalysis(null);
      return;
    }
    let cancelled = false;
    setAnalyzing(true);
    const timer = window.setTimeout(() => {
      api
        .analyze(draft)
        .then((result) => {
          if (!cancelled) setAnalysis(result);
        })
        .catch(() => {
          if (!cancelled) setAnalysis(null);
        })
        .finally(() => {
          if (!cancelled) setAnalyzing(false);
        });
    }, 420);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
      setAnalyzing(false);
    };
  }, [draft]);

  const toggleDiet = (tag: string) =>
    setDiet((current) =>
      current.includes(tag) ? current.filter((t) => t !== tag) : [...current, tag],
    );

  const submit = async () => {
    if (!draft.title || draft.ingredients.length < 3 || draft.steps.length < 2) return;
    setSaving(true);
    setError(null);
    try {
      await onUpload(draft);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Could not share that recipe");
      setSaving(false);
    }
  };

  const ready = draft.title.length >= 3 && draft.ingredients.length >= 3 && draft.steps.length >= 2;

  return (
    <div className="modal-backdrop" role="presentation" onClick={onClose}>
      <div
        className="modal upload-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="upload-title"
        onClick={(event) => event.stopPropagation()}
      >
        <button type="button" className="modal-close" onClick={onClose} aria-label="Close upload">
          ×
        </button>
        <div className="upload-body">
          <div className="eyebrow">Share with the community</div>
          <h2 id="upload-title">Add your own recipe</h2>
          <p className="create-help">
            Simmer reads the text to infer the dish, technique, diet and per-serving macros.
            Quantities are estimated from the ingredient lines — write them like “400 g chicken”
            or “2 tbsp olive oil” for the best guess.
          </p>

          <div className="upload-columns">
            <div className="upload-form">
              <label className="field">
                <span>Title</span>
                <input
                  autoFocus
                  value={title}
                  onChange={(event) => setTitle(event.target.value)}
                  placeholder="e.g. Charred Broccoli & Chickpea Salad"
                  maxLength={120}
                />
              </label>

              <div className="upload-row">
                <label className="field">
                  <span>Cuisine</span>
                  <select
                    value={cuisine}
                    onChange={(event) => setCuisine(event.target.value)}
                  >
                    {cuisines.map((tag) => (
                      <option key={tag.id} value={tag.id}>
                        {tag.label}
                      </option>
                    ))}
                  </select>
                </label>
                <label className="field narrow">
                  <span>Serves</span>
                  <input
                    type="number"
                    min={1}
                    max={12}
                    value={servings}
                    onChange={(event) => setServings(Number(event.target.value))}
                  />
                </label>
                <label className="field narrow">
                  <span>Minutes</span>
                  <input
                    type="number"
                    min={5}
                    max={600}
                    step={5}
                    value={timeMin}
                    onChange={(event) => setTimeMin(Number(event.target.value))}
                  />
                </label>
              </div>

              <label className="field">
                <span>Short description (optional)</span>
                <input
                  value={blurb}
                  onChange={(event) => setBlurb(event.target.value)}
                  placeholder="What makes it yours?"
                  maxLength={240}
                />
              </label>

              <label className="field">
                <span>Ingredients — one per line ({draft.ingredients.length})</span>
                <textarea
                  rows={7}
                  value={ingredientsText}
                  onChange={(event) => setIngredientsText(event.target.value)}
                  placeholder={"1 head broccoli, 400 g\n1 tin chickpeas\n2 tbsp olive oil\n1 lemon"}
                />
              </label>

              <label className="field">
                <span>Method — one step per line ({draft.steps.length})</span>
                <textarea
                  rows={5}
                  value={stepsText}
                  onChange={(event) => setStepsText(event.target.value)}
                  placeholder={"Heat the oven to 220C and roast the broccoli.\nToss with chickpeas and lemon."}
                />
              </label>

              <div className="field">
                <span>Declared diet (optional)</span>
                <div className="filter-chips">
                  {DIETS.map((tag) => (
                    <button
                      key={tag}
                      type="button"
                      className={`filter-chip ${diet.includes(tag) ? "active" : ""}`}
                      onClick={() => toggleDiet(tag)}
                      aria-pressed={diet.includes(tag)}
                    >
                      {prettyTag(tag)}
                    </button>
                  ))}
                </div>
              </div>
            </div>

            <aside className="analysis-preview">
              <div className="panel-title-row">
                <span className="panel-title">Engine read</span>
                {analyzing && <span className="muted-small">analysing…</span>}
              </div>
              {!analysis && (
                <p className="empty-note">
                  Start listing ingredients to see the inferred dish, technique and macros.
                </p>
              )}
              {analysis && (
                <>
                  <div className="analysis-hero">
                    <span className="analysis-emoji">
                      {analysis.dishType === "salad"
                        ? "🥗"
                        : analysis.dishType === "soup"
                          ? "🍲"
                          : analysis.dishType === "pasta"
                            ? "🍝"
                            : analysis.dishType === "curry"
                              ? "🍛"
                              : analysis.dishType === "bowl"
                                ? "🥣"
                                : "🍳"}
                    </span>
                    <div>
                      <strong>{prettyTag(analysis.dishType)}</strong>
                      <div className="muted-small">{prettyTag(analysis.technique)}</div>
                    </div>
                    <span className="origin-pill uploaded">{analysis.dietKind}</span>
                  </div>

                  <div className="macro-grid">
                    <Macro label="kcal" value={analysis.macros.kcal} />
                    <Macro label="protein" value={`${analysis.macros.protein} g`} />
                    <Macro label="carbs" value={`${analysis.macros.carbs} g`} />
                    <Macro label="fat" value={`${analysis.macros.fat} g`} />
                    <Macro label="fibre" value={`${analysis.macros.fiber} g`} />
                  </div>

                  <div className="analysis-flags">
                    {analysis.vegan && <span className="badge">vegan</span>}
                    {analysis.vegetarian && !analysis.vegan && <span className="badge">vegetarian</span>}
                    {analysis.pescatarian && <span className="badge">pescatarian</span>}
                    {analysis.glutenFree && <span className="badge">gluten free</span>}
                    {analysis.dairyFree && <span className="badge">dairy free</span>}
                    {analysis.lowCarb && <span className="badge">low carb</span>}
                    {analysis.highProtein && <span className="badge">high protein</span>}
                  </div>

                  <p className="analysis-note">
                    Estimated from ingredients, divided by {servings} serving{servings === 1 ? "" : "s"}.
                    {" "}Difficulty: {analysis.difficulty}.
                  </p>
                </>
              )}
            </aside>
          </div>

          {error && <div className="error-banner">{error}</div>}

          <div className="create-footer">
            <button type="button" className="ghost" onClick={onClose}>
              Cancel
            </button>
            <button
              type="button"
              className="cta"
              onClick={submit}
              disabled={saving || !ready}
            >
              {saving ? "Sharing…" : "Share recipe"}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

function Macro({ label, value }: { label: string; value: number | string }) {
  return (
    <div className="macro-cell">
      <strong>{value}</strong>
      <span>{label}</span>
    </div>
  );
}
