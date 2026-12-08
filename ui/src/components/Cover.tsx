import { useId } from "react";
import type { Cover as CoverSpec } from "../types";

interface Props {
  cover: CoverSpec;
  generated?: boolean;
}

export function Cover({ cover, generated }: Props) {
  const rawId = useId();
  const gradientId = `cover-${rawId.replace(/[^a-zA-Z0-9_-]/g, "")}`;
  const h1 = cover.hueA;
  const h2 = cover.hueB;

  return (
    <div className="cover">
      <svg
        viewBox="0 0 400 240"
        preserveAspectRatio="xMidYMid slice"
        role="img"
        aria-label="Procedural cover art for this recipe"
      >
        <defs>
          <linearGradient id={gradientId} x1="0" y1="0" x2="1" y2="1">
            <stop offset="0%" stopColor={`hsl(${h1} 58% 54%)`} />
            <stop offset="100%" stopColor={`hsl(${h2} 52% 34%)`} />
          </linearGradient>
        </defs>
        <rect width="400" height="240" fill={`url(#${gradientId})`} />
        <Pattern pattern={cover.pattern} />
        <circle cx="330" cy="52" r="66" fill="rgba(255,255,255,0.08)" />
        <circle cx="62" cy="205" r="88" fill="rgba(0,0,0,0.08)" />
        <text
          x="200"
          y="148"
          textAnchor="middle"
          dominantBaseline="middle"
          fontSize="66"
          style={{ filter: "drop-shadow(0 6px 10px rgba(0,0,0,0.18))" }}
        >
          {cover.glyph}
        </text>
      </svg>
      {generated && <span className="cover-badge">✦ generated</span>}
    </div>
  );
}

function Pattern({ pattern }: { pattern: number }) {
  const stroke = "rgba(255,255,255,0.16)";
  switch (pattern % 6) {
    case 0:
      return (
        <g stroke={stroke} strokeWidth="1.4" fill="none">
          {[0, 1, 2, 3, 4].map((i) => (
            <circle key={i} cx="80" cy="80" r={34 + i * 22} />
          ))}
        </g>
      );
    case 1:
      return (
        <g stroke={stroke} strokeWidth="2">
          {Array.from({ length: 14 }).map((_, i) => (
            <line key={i} x1={-40 + i * 36} y1="0" x2={60 + i * 36} y2="240" />
          ))}
        </g>
      );
    case 2:
      return (
        <g fill="rgba(255,255,255,0.10)">
          <ellipse cx="90" cy="60" rx="86" ry="54" />
          <ellipse cx="330" cy="190" rx="100" ry="62" />
          <ellipse cx="250" cy="30" rx="58" ry="34" />
        </g>
      );
    case 3:
      return (
        <g stroke={stroke} strokeWidth="1.2">
          {Array.from({ length: 9 }).map((_, i) => (
            <line key={`v${i}`} x1={i * 50} y1="0" x2={i * 50} y2="240" />
          ))}
          {Array.from({ length: 6 }).map((_, i) => (
            <line key={`h${i}`} x1="0" y1={i * 48} x2="400" y2={i * 48} />
          ))}
        </g>
      );
    case 4:
      return (
        <g stroke={stroke} strokeWidth="2" fill="none">
          {[0, 1, 2].map((i) => (
            <path
              key={i}
              d={`M -20 ${92 + i * 34} Q 60 ${58 + i * 34} 140 ${92 + i * 34} T 300 ${92 + i * 34} T 460 ${92 + i * 34}`}
            />
          ))}
        </g>
      );
    default:
      return (
        <g fill="rgba(255,255,255,0.09)">
          <polygon points="0,240 120,80 240,240" />
          <polygon points="180,240 300,110 420,240" />
        </g>
      );
  }
}
