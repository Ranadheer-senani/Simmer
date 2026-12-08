import { useEffect } from "react";
import type { FeedCard } from "../types";
import { Cover } from "./Cover";

interface Props {
  cards: FeedCard[];
  loading: boolean;
  error: string | null;
  onClose: () => void;
  onOpen: (card: FeedCard) => void;
  onUnlike: (card: FeedCard) => void;
}

export function SavedModal({ cards, loading, error, onClose, onOpen, onUnlike }: Props) {
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const generated = cards.filter((card) => card.recipe.origin === "generated").length;

  return (
    <div className="modal-backdrop" role="presentation" onClick={onClose}>
      <div
        className="modal saved-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="saved-title"
        onClick={(event) => event.stopPropagation()}
      >
        <button type="button" className="modal-close" onClick={onClose} aria-label="Close saved recipes">
          ×
        </button>

        <div className="saved-body">
          <div className="eyebrow">Your shelf</div>
          <h2 id="saved-title">Saved recipes</h2>
          <p className="saved-help">
            Saving a generated recipe publishes it to the shared corpus. Anyone who matches you above
            the threshold can then receive it as a collaborative card, attributed to you.
          </p>

          {error && <div className="error-banner">{error}</div>}

          {loading && <div className="saved-empty">Loading your saves…</div>}

          {!loading && !error && cards.length === 0 && (
            <div className="saved-empty">
              Nothing saved yet. Hearts on the feed write here — generated or community.
            </div>
          )}

          {cards.length > 0 && (
            <>
              <div className="saved-summary">
                <span>
                  <strong>{cards.length}</strong> saved
                </span>
                <span>
                  <strong>{generated}</strong> generated
                </span>
                <span>
                  <strong>{cards.length - generated}</strong> community
                </span>
              </div>

              <div className="saved-list">
                {cards.map((card) => (
                  <div key={card.recipe.id} className="saved-row">
                    <button
                      type="button"
                      className="saved-thumb"
                      onClick={() => onOpen(card)}
                      aria-label={`Open ${card.recipe.title}`}
                    >
                      <Cover cover={card.recipe.cover} generated={card.recipe.origin === "generated"} />
                    </button>
                    <button type="button" className="saved-info" onClick={() => onOpen(card)}>
                      <h3>{card.recipe.title}</h3>
                      <div className="saved-reason">{card.reason.text}</div>
                      <div className="saved-meta">
                        <span>{card.recipe.timeMin} min</span>
                        <span>{card.recipe.cuisine.replace(/-/g, " ")}</span>
                        <span className={`origin-pill ${card.recipe.origin}`}>
                          {card.recipe.origin === "generated" ? "generated" : "community"}
                        </span>
                        {card.sources.length > 0 && (
                          <span>
                            via {card.sources.map((source) => source.name).join(", ")}
                          </span>
                        )}
                      </div>
                    </button>
                    <button
                      type="button"
                      className="like liked"
                      onClick={() => onUnlike(card)}
                      title="Remove from saved"
                      aria-label={`Remove ${card.recipe.title} from saved`}
                    >
                      ♥
                    </button>
                  </div>
                ))}
              </div>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
