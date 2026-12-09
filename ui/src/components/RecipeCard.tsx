import type { FeedCard } from "../types";
import { Cover } from "./Cover";

interface Props {
  card: FeedCard;
  onOpen: (card: FeedCard) => void;
  onLike: (card: FeedCard) => void;
}

const REASON_ICON: Record<string, string> = {
  collaborative: "👥",
  generated: "✨",
  synthesis: "🧪",
  popular: "🔥",
  relaxed: "≈",
};

export function prettyTag(tag: string): string {
  const words = tag.replace(/-/g, " ");
  return words.charAt(0).toUpperCase() + words.slice(1);
}

export function RecipeCard({ card, onOpen, onLike }: Props) {
  const { recipe, reason, liked } = card;
  return (
    <article
      className={`card ${recipe.origin === "generated" ? "card-generated" : ""} ${
        recipe.origin === "uploaded" ? "card-uploaded" : ""
      }`}
      onClick={() => onOpen(card)}
      tabIndex={0}
      onKeyDown={(event) => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          onOpen(card);
        }
      }}
      aria-label={`${recipe.title}. ${reason.text}`}
    >
      <Cover cover={recipe.cover} generated={recipe.origin === "generated"} />
      <div className="card-body">
        <div className={`reason reason-${reason.kind}`} title={reason.text}>
          <span aria-hidden>{REASON_ICON[reason.kind] ?? "•"}</span>
          <span className="reason-text">{reason.text}</span>
        </div>
        <h3>{recipe.title}</h3>
        <p className="blurb">{recipe.blurb}</p>
        <div className="meta">
          <span>⏱ {recipe.timeMin} min</span>
          <span>🍽 serves {recipe.servings}</span>
          <span className="cuisine">{prettyTag(recipe.cuisine)}</span>
        </div>
        <div className="meta macro-meta">
          <span>🔥 {recipe.analysis.macros.kcal} kcal</span>
          <span>💪 {recipe.analysis.macros.protein} g protein</span>
        </div>
        <div className="diet-badges">
          {recipe.diet.slice(0, 3).map((diet) => (
            <span key={diet} className="badge">
              {prettyTag(diet)}
            </span>
          ))}
          {recipe.source && (
            <span className="badge badge-grounded" title={recipe.source}>
              grounded
            </span>
          )}
        </div>
        <div className="card-foot">
          <span className="source-count">
            {card.sources.length > 0
              ? `${card.sources.length} neighbor${card.sources.length > 1 ? "s" : ""}`
              : recipe.origin === "generated"
                ? "composed"
                : recipe.origin === "uploaded"
                  ? "shared by a cook"
                  : "community"}
          </span>
          <button
            type="button"
            className={`like ${liked ? "liked" : ""}`}
            onClick={(event) => {
              event.stopPropagation();
              onLike(card);
            }}
            aria-label={liked ? "Unlike recipe" : "Like recipe"}
            aria-pressed={liked}
          >
            {liked ? "♥" : "♡"}
          </button>
        </div>
      </div>
    </article>
  );
}
