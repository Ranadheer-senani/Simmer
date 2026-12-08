import { useMemo, useState } from "react";
import type { Interest, TagInfo } from "../types";

interface Props {
  tags: TagInfo[];
  interests: Interest[];
  onToggle: (tag: string) => void;
}

const GROUPS: { id: string; label: string }[] = [
  { id: "cuisine", label: "Cuisine" },
  { id: "diet", label: "Diet" },
  { id: "ingredient", label: "Ingredient" },
  { id: "technique", label: "Technique" },
  { id: "time", label: "Time" },
  { id: "mood", label: "Mood" },
];

export function TagPicker({ tags, interests, onToggle }: Props) {
  const [group, setGroup] = useState("cuisine");
  const [query, setQuery] = useState("");
  const selected = useMemo(() => new Set(interests.map((i) => i.tag)), [interests]);

  const counts = useMemo(() => {
    const map: Record<string, number> = {};
    for (const interest of interests) {
      const tag = tags.find((t) => t.id === interest.tag);
      if (tag) map[tag.group] = (map[tag.group] ?? 0) + 1;
    }
    return map;
  }, [interests, tags]);

  const visible = useMemo(() => {
    const q = query.trim().toLowerCase();
    return tags.filter(
      (tag) =>
        tag.group === group &&
        (q === "" || tag.label.toLowerCase().includes(q) || tag.id.includes(q)),
    );
  }, [group, query, tags]);

  const selectedTags = useMemo(
    () =>
      interests
        .map((interest) => tags.find((tag) => tag.id === interest.tag))
        .filter((tag): tag is TagInfo => Boolean(tag)),
    [interests, tags],
  );

  return (
    <div className="tag-picker">
      <div className="selected-tags">
        {selectedTags.length === 0 && <span className="hint">Pick a few interests to steer the feed.</span>}
        {selectedTags.map((tag) => (
          <button
            key={tag.id}
            type="button"
            className="selected-chip"
            onClick={() => onToggle(tag.id)}
            title={`Remove ${tag.label}`}
          >
            <span aria-hidden>{tag.emoji}</span> {tag.label} <span className="x">×</span>
          </button>
        ))}
      </div>

      <div className="group-tabs" role="tablist" aria-label="Interest categories">
        {GROUPS.map((item) => (
          <button
            key={item.id}
            type="button"
            role="tab"
            aria-selected={group === item.id}
            className={`group-tab ${group === item.id ? "active" : ""}`}
            onClick={() => setGroup(item.id)}
          >
            {item.label}
            {counts[item.id] ? <span className="count">{counts[item.id]}</span> : null}
          </button>
        ))}
      </div>

      <input
        className="search"
        type="search"
        value={query}
        onChange={(event) => setQuery(event.target.value)}
        placeholder={`Search ${GROUPS.find((g) => g.id === group)?.label.toLowerCase()}…`}
        aria-label="Search interests"
      />

      <div className="tag-grid">
        {visible.map((tag) => (
          <button
            key={tag.id}
            type="button"
            className={`tag ${selected.has(tag.id) ? "selected" : ""}`}
            onClick={() => onToggle(tag.id)}
            aria-pressed={selected.has(tag.id)}
          >
            <span aria-hidden>{tag.emoji}</span>
            {tag.label}
          </button>
        ))}
        {visible.length === 0 && <span className="hint">No tags match that search.</span>}
      </div>
    </div>
  );
}
