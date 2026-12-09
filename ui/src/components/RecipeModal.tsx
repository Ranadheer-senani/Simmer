import { useEffect } from "react";
import type { FeedCard } from "../types";
import { Cover } from "./Cover";
import { prettyTag } from "./RecipeCard";

interface Props {
  card: FeedCard;
  tagLabels: Record<string, string>;
  activeUserId: string;
  userNames: Record<string, string>;
  onClose: () => void;
  onLike: (card: FeedCard) => void;
}

const ORIGIN_LABEL: Record<string, string> = {
  generated: "generated",
  uploaded: "shared",
  seed: "community",
};

export function RecipeModal({
  card,
  tagLabels,
  activeUserId,
  userNames,
  onClose,
  onLike,
}: Props) {
  const { recipe, reason, sources, liked } = card;
  const authorName = userNames[recipe.author];
  const fromAnotherCook =
    recipe.origin === "generated" && recipe.author !== activeUserId && Boolean(authorName);
  const analysis = recipe.analysis;

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  return (
    <div className="modal-backdrop" role="presentation" onClick={onClose}>
      <div
        className="modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="recipe-title"
        onClick={(event) => event.stopPropagation()}
      >
        <button type="button" className="modal-close" onClick={onClose} aria-label="Close recipe">
          ×
        </button>
        <Cover cover={recipe.cover} generated={recipe.origin === "generated"} />

        <div className="modal-body">
          <div className={`reason reason-${reason.kind}`}>
            <span aria-hidden>
              {reason.kind === "collaborative"
                ? "👥"
                : reason.kind === "synthesis"
                  ? "🧪"
                  : reason.kind === "popular"
                    ? "🔥"
                    : reason.kind === "relaxed"
                      ? "≈"
                      : "✨"}
            </span>
            <span>{reason.text}</span>
          </div>

          <h2 id="recipe-title">{recipe.title}</h2>
          <p className="modal-blurb">{recipe.blurb}</p>

          <div className="modal-meta">
            <span>⏱ {recipe.timeMin} min</span>
            <span>🍽 serves {recipe.servings}</span>
            <span>🍳 {prettyTag(recipe.archetype)}</span>
            <span>🌍 {prettyTag(recipe.cuisine)}</span>
            {recipe.origin === "uploaded" && authorName && (
              <span>👤 shared by {authorName}</span>
            )}
            {fromAnotherCook && <span>👤 composed for {authorName}</span>}
            <span className={`origin-pill ${recipe.origin}`}>
              {ORIGIN_LABEL[recipe.origin] ?? recipe.origin}
            </span>
            {recipe.source && <span className="origin-pill grounded">grounded</span>}
          </div>

          {analysis && analysis.macros.kcal > 0 && (
            <div className="modal-macros">
              <Macro label="kcal" value={analysis.macros.kcal} />
              <Macro label="protein" value={`${analysis.macros.protein} g`} />
              <Macro label="carbs" value={`${analysis.macros.carbs} g`} />
              <Macro label="fat" value={`${analysis.macros.fat} g`} />
              <Macro label="fibre" value={`${analysis.macros.fiber} g`} />
              <span className="macro-per">per serving</span>
            </div>
          )}

          {analysis && (
            <section className="modal-section analysis-section">
              <h3>Engine read</h3>
              <div className="analysis-flags">
                <span className="badge">{prettyTag(analysis.dishType)}</span>
                <span className="badge">{prettyTag(analysis.technique)}</span>
                <span className="badge">{analysis.dietKind}</span>
                {analysis.glutenFree && <span className="badge">gluten free</span>}
                {analysis.dairyFree && <span className="badge">dairy free</span>}
                {analysis.lowCarb && <span className="badge">low carb</span>}
                {analysis.highProtein && <span className="badge">high protein</span>}
              </div>
              {analysis.keyIngredients.length > 0 && (
                <p className="analysis-note">
                  Key ingredients:{" "}
                  {analysis.keyIngredients
                    .map((id) => tagLabels[id] ?? prettyTag(id))
                    .join(", ")}
                  . Difficulty: {analysis.difficulty}.
                  {analysis.estimated ? " Macros are estimated from the text." : ""}
                </p>
              )}
            </section>
          )}

          {sources.length > 0 && (
            <section className="modal-section">
              <h3>Signals</h3>
              <div className="source-list">
                {sources.map((source) => (
                  <div key={source.id} className="source-row">
                    <span className="avatar">{source.name.slice(0, 1)}</span>
                    <span className="source-name">{source.name}</span>
                    <span className="source-sim">{Math.round(source.sim * 100)}% match</span>
                  </div>
                ))}
              </div>
            </section>
          )}

          {recipe.origin === "generated" && (
            <section className="modal-section generated-note">
              <h3>How this was made</h3>
              <p>
                Composed by Simmer&apos;s recipe grammar
                {authorName ? ` for ${authorName}` : ""} from{" "}
                {recipe.basedOn.length > 0
                  ? recipe.basedOn.map((tag) => tagLabels[tag] ?? prettyTag(tag)).join(", ")
                  : "the active profile"}
                . The generator picks a cuisine, format and ingredients, then checks the requested
                diet, time budget and cuisine affinities. No language or image model is involved —
                the same seed always produces the same recipe.
                {fromAnotherCook
                  ? ` ${authorName} saved this card, which is how it can reach other cooks with similar taste.`
                  : ""}
              </p>
            </section>
          )}

          {recipe.source && (
            <section className="modal-section">
              <h3>Grounded source</h3>
              <p>
                This recipe is adapted from {recipe.source}. The prototype embeds a curated slice
                of real recipe text at build time; it does not call a model or a recipe API at
                runtime.
                {recipe.sourceUrl && (
                  <>
                    {" "}
                    <a href={recipe.sourceUrl} target="_blank" rel="noreferrer">
                      Dataset attribution
                    </a>
                    .
                  </>
                )}
              </p>
            </section>
          )}

          {recipe.origin === "uploaded" && (
            <section className="modal-section">
              <h3>From the community</h3>
              <p>
                {authorName ?? "A Simmer cook"} shared this recipe. Simmer inferred the dish,
                technique, dietary flags and macros from the ingredient and method text, so the
                numbers are estimates rather than lab measurements.
              </p>
            </section>
          )}

          <div className="modal-columns">
            <section className="modal-section">
              <h3>Ingredients</h3>
              <ul className="ingredients">
                {recipe.ingredients.map((item) => (
                  <li key={item}>{item}</li>
                ))}
              </ul>
            </section>
            <section className="modal-section">
              <h3>Method</h3>
              <ol className="steps">
                {recipe.steps.map((step, index) => (
                  <li key={index}>{step}</li>
                ))}
              </ol>
            </section>
          </div>

          <div className="modal-tags">
            {recipe.tags.slice(0, 14).map((tag) => (
              <span key={tag} className="tag tiny">
                {tagLabels[tag] ?? prettyTag(tag)}
              </span>
            ))}
          </div>

          <div className="modal-footer">
            <span className="seed">seed {recipe.seed.toString(16)}</span>
            <button
              type="button"
              className={`like big ${liked ? "liked" : ""}`}
              onClick={() => onLike(card)}
            >
              {liked ? "♥ Saved" : "♡ Save"}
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
