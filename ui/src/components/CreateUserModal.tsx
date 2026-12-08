import { useEffect, useState } from "react";
import type { Interest, TagInfo } from "../types";
import { TagPicker } from "./TagPicker";

interface Props {
  tags: TagInfo[];
  onClose: () => void;
  onCreate: (name: string, interests: Interest[]) => Promise<void>;
}

export function CreateUserModal({ tags, onClose, onCreate }: Props) {
  const [name, setName] = useState("");
  const [interests, setInterests] = useState<Interest[]>([]);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const toggle = (tag: string) => {
    setInterests((current) =>
      current.some((i) => i.tag === tag)
        ? current.filter((i) => i.tag !== tag)
        : [...current, { tag, weight: 0.8 }],
    );
  };

  const submit = async () => {
    if (!name.trim() || interests.length === 0) return;
    setSaving(true);
    setError(null);
    try {
      await onCreate(name.trim(), interests);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Could not create profile");
      setSaving(false);
    }
  };

  return (
    <div className="modal-backdrop" role="presentation" onClick={onClose}>
      <div
        className="modal create-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="create-title"
        onClick={(event) => event.stopPropagation()}
      >
        <button type="button" className="modal-close" onClick={onClose} aria-label="Close">
          ×
        </button>
        <div className="create-body">
          <div className="eyebrow">Cold-start simulator</div>
          <h2 id="create-title">Build a profile with no history</h2>
          <p className="create-help">
            This user has zero saves and only the interests you choose. If no neighbor clears the
            threshold, the feed must be generated — exactly the case the prototype is about.
          </p>

          <label className="field">
            <span>Name</span>
            <input
              autoFocus
              value={name}
              onChange={(event) => setName(event.target.value)}
              placeholder="e.g. Sam, fermented-food enthusiast"
              maxLength={60}
            />
          </label>

          <div className="field">
            <span>Interests ({interests.length})</span>
            <TagPicker tags={tags} interests={interests} onToggle={toggle} />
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
              disabled={saving || !name.trim() || interests.length === 0}
            >
              {saving ? "Creating…" : "Create profile"}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
