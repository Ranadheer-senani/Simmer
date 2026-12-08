import { useEffect } from "react";
import type { Recipe } from "../types";
import { Cover } from "./Cover";

interface Props {
  recipes: Recipe[];
  loading: boolean;
  error: string | null;
  userNames: Record<string, string>;
  onClose: () => void;
  onOpen: (recipe: Recipe) => void;
}

export function CommunityModal({
  recipes,
  loading,
  error,
  userNames,
  onClose,
  onOpen,
}: Props) {
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const uploaded = recipes.filter((recipe) => recipe.origin === "uploaded").length;

  return (
    <div className="modal-backdrop" role="presentation" onClick={onClose}>
      <div
        className="modal community-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="community-title"
        onClick={(event) => event.stopPropagation()}
      >
        <button type="button" className="modal-close" onClick={onClose} aria-label="Close community">
          ×
        </button>
        <div className="saved-body">
          <div className="eyebrow">Community kitchen</div>
          <h2 id="community-title">Recipes people shared</h2>
          <p className="saved-help">
            Newest uploads first, then the seeded corpus — filtered by your active feed filters.
            Saving any of these puts it on your shelf and strengthens the collaborative graph.
          </p>

          {error && <div className="error-banner">{error}</div>}
          {loading && <div className="saved-empty">Loading community recipes…</div>}
          {!loading && !error && recipes.length === 0 && (
            <div className="saved-empty">
              Nothing matches those filters yet. Try clearing a filter or share the first recipe.
            </div>
          )}

          {recipes.length > 0 && (
            <div className="saved-summary">
              <span>
                <strong>{recipes.length}</strong> shown
              </span>
              <span>
                <strong>{uploaded}</strong> uploads
              </span>
              <span>
                <strong>{recipes.length - uploaded}</strong> seeded
              </span>
            </div>
          )}

          <div className="community-grid">
            {recipes.map((recipe) => (
              <button
                key={recipe.id}
                type="button"
                className="community-card"
                onClick={() => onOpen(recipe)}
              >
                <Cover cover={recipe.cover} generated={recipe.origin === "generated"} />
                <div className="community-body">
                  <div className="community-top">
                    <span className={`origin-pill ${recipe.origin}`}>
                      {recipe.origin === "uploaded"
                        ? `by ${userNames[recipe.author] ?? "a cook"}`
                        : "seeded"}
                    </span>
                    <span className="community-kcal">{recipe.analysis.macros.kcal} kcal</span>
                  </div>
                  <h3>{recipe.title}</h3>
                  <div className="community-meta">
                    <span>⏱ {recipe.timeMin} min</span>
                    <span>🍽 {recipe.servings}</span>
                    <span>{recipe.analysis.dishType.replace(/-/g, " ")}</span>
                  </div>
                  <div className="diet-badges">
                    {recipe.diet.slice(0, 3).map((diet) => (
                      <span key={diet} className="badge">
                        {diet.replace(/-/g, " ")}
                      </span>
                    ))}
                  </div>
                </div>
              </button>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
