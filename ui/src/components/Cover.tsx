import { useId } from "react";
import type { Cover as CoverSpec } from "../types";

interface Props {
  cover: CoverSpec;
  generated?: boolean;
}

export function Cover({ cover, generated }: Props) {
  const rawId = useId();
  const uid = rawId.replace(/[^a-zA-Z0-9_-]/g, "");
  const gradientId = `cover-g-${uid}`;
  const glowId = `cover-glow-${uid}`;
  const vignetteId = `cover-v-${uid}`;
  const plateId = `cover-plate-${uid}`;
  const clipId = `cover-clip-${uid}`;
  const h1 = cover.hueA;
  const h2 = cover.hueB;
  const h3 = (h1 + 32) % 360;
  const p = cover.pattern;

  // Deterministic placements derived from the pattern byte.
  const blobs = Array.from({ length: 5 }, (_, i) => {
    const seed = (p * 37 + i * 71) % 100;
    return {
      cx: 60 + ((seed * 2.9) % 300),
      cy: 40 + ((seed * 1.7) % 180),
      rx: 22 + ((seed * 0.7) % 46),
      ry: 16 + ((seed * 0.5) % 34),
      hue: (h1 + i * 28 + seed) % 360,
      opacity: 0.16 + (i % 3) * 0.05,
    };
  });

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
            <stop offset="0%" stopColor={`hsl(${h1} 62% 56%)`} />
            <stop offset="52%" stopColor={`hsl(${(h1 + h2) / 2} 55% 44%)`} />
            <stop offset="100%" stopColor={`hsl(${h2} 48% 26%)`} />
          </linearGradient>
          <radialGradient id={glowId} cx="35%" cy="28%" r="70%">
            <stop offset="0%" stopColor={`hsl(${h3} 90% 78%)`} stopOpacity="0.55" />
            <stop offset="60%" stopColor={`hsl(${h3} 80% 60%)`} stopOpacity="0.12" />
            <stop offset="100%" stopColor="transparent" stopOpacity="0" />
          </radialGradient>
          <radialGradient id={vignetteId} cx="50%" cy="50%" r="72%">
            <stop offset="55%" stopColor="black" stopOpacity="0" />
            <stop offset="100%" stopColor="black" stopOpacity="0.38" />
          </radialGradient>
          <radialGradient id={plateId} cx="42%" cy="36%" r="70%">
            <stop offset="0%" stopColor={`hsl(${(h1 + 12) % 360} 40% 96%)`} stopOpacity="0.95" />
            <stop offset="70%" stopColor={`hsl(${(h2 + 10) % 360} 30% 82%)`} stopOpacity="0.9" />
            <stop offset="100%" stopColor={`hsl(${h2} 34% 66%)`} stopOpacity="0.92" />
          </radialGradient>
          <clipPath id={clipId}>
            <rect width="400" height="240" rx="0" />
          </clipPath>
        </defs>

        <g clipPath={`url(#${clipId})`}>
          <rect width="400" height="240" fill={`url(#${gradientId})`} />
          <rect width="400" height="240" fill={`url(#${glowId})`} />

          <Pattern pattern={p} hueA={h1} hueB={h2} />

          {blobs.map((blob, i) => (
            <ellipse
              key={i}
              cx={blob.cx}
              cy={blob.cy}
              rx={blob.rx}
              ry={blob.ry}
              fill={`hsl(${blob.hue} 72% 58%)`}
              opacity={blob.opacity}
            />
          ))}

          {/* Plate / serving vessel */}
          <g transform="translate(200 128)">
            <ellipse cx="4" cy="8" rx="104" ry="76" fill="rgba(0,0,0,0.22)" />
            <ellipse cx="0" cy="0" rx="102" ry="74" fill={`url(#${plateId})`} />
            <ellipse
              cx="0"
              cy="0"
              rx="82"
              ry="58"
              fill="none"
              stroke={`hsl(${h2} 30% 40%)`}
              strokeOpacity="0.28"
              strokeWidth="2"
            />
            <ellipse
              cx="0"
              cy="0"
              rx="64"
              ry="44"
              fill={`hsl(${(h1 + 8) % 360} 46% 68%)`}
              fillOpacity="0.28"
            />
            {p % 3 === 0 && (
              <g fill={`hsl(${(h2 + 20) % 360} 60% 46%)`} fillOpacity="0.5">
                <circle cx="-34" cy="-12" r="10" />
                <circle cx="-16" cy="8" r="8" />
                <circle cx="26" cy="-6" r="9" />
                <circle cx="36" cy="14" r="6" />
                <circle cx="2" cy="18" r="7" />
              </g>
            )}
            {p % 3 === 1 && (
              <g stroke={`hsl(${h1} 55% 40%)`} strokeOpacity="0.4" strokeWidth="3" fill="none">
                <path d="M -44 0 Q -22 -18 0 0 T 44 0" />
                <path d="M -44 12 Q -22 -6 0 12 T 44 12" />
              </g>
            )}
            {p % 3 === 2 && (
              <g fill={`hsl(${(h1 + 40) % 360} 70% 52%)`} fillOpacity="0.55">
                <path d="M -40 8 L -12 -16 L 10 4 L 34 -14 L 48 10 Z" />
              </g>
            )}
            <text
              x="0"
              y="6"
              textAnchor="middle"
              dominantBaseline="middle"
              fontSize="60"
              style={{ filter: "drop-shadow(0 8px 12px rgba(0,0,0,0.28))" }}
            >
              {cover.glyph}
            </text>
          </g>

          {/* Steam / aroma */}
          {(p % 4 === 0 || p % 4 === 2) && (
            <g
              stroke="rgba(255,255,255,0.34)"
              strokeWidth="2.2"
              strokeLinecap="round"
              fill="none"
            >
              <path d="M 288 44 c -10 -12 8 -18 -2 -30" opacity="0.7" />
              <path d="M 306 52 c -10 -12 8 -18 -2 -30" opacity="0.45" />
              <path d="M 322 46 c -10 -12 8 -18 -2 -30" opacity="0.3" />
            </g>
          )}

          {/* Speckle texture */}
          <g fill="rgba(255,255,255,0.5)">
            {Array.from({ length: 40 }).map((_, i) => {
              const s = (p * 53 + i * 29) % 1000;
              return (
                <circle
                  key={i}
                  cx={(s * 0.4) % 400}
                  cy={(s * 0.23) % 240}
                  r={s % 5 === 0 ? 1.4 : 0.7}
                  opacity={0.12 + (i % 4) * 0.04}
                />
              );
            })}
          </g>

          <rect width="400" height="240" fill={`url(#${vignetteId})`} />
          <rect
            x="0"
            y="0"
            width="400"
            height="120"
            fill="white"
            opacity="0.04"
          />
        </g>
      </svg>
      {generated && <span className="cover-badge">✦ generated</span>}
    </div>
  );
}

function Pattern({
  pattern,
  hueA,
  hueB,
}: {
  pattern: number;
  hueA: number;
  hueB: number;
}) {
  const stroke = "rgba(255,255,255,0.18)";
  const accent = `hsl(${(hueA + 60) % 360} 70% 60%)`;
  const hue = (hueB + 180) % 360;

  switch (pattern % 8) {
    case 0:
      return (
        <g stroke={stroke} strokeWidth="1.4" fill="none">
          {[0, 1, 2, 3, 4, 5].map((i) => (
            <circle key={i} cx="72" cy="70" r={30 + i * 20} />
          ))}
        </g>
      );
    case 1:
      return (
        <g stroke={stroke} strokeWidth="2">
          {Array.from({ length: 16 }).map((_, i) => (
            <line key={i} x1={-40 + i * 34} y1="0" x2={60 + i * 34} y2="240" />
          ))}
        </g>
      );
    case 2:
      return (
        <g>
          <g fill="rgba(255,255,255,0.08)">
            <ellipse cx="90" cy="60" rx="86" ry="54" />
            <ellipse cx="330" cy="190" rx="100" ry="62" />
            <ellipse cx="250" cy="30" rx="58" ry="34" />
          </g>
          <g stroke={accent} strokeOpacity="0.35" strokeWidth="1.2" fill="none">
            {Array.from({ length: 5 }).map((_, i) => (
              <circle key={i} cx="330" cy="60" r={18 + i * 12} />
            ))}
          </g>
        </g>
      );
    case 3:
      return (
        <g stroke={stroke} strokeWidth="1.2">
          {Array.from({ length: 10 }).map((_, i) => (
            <line key={`v${i}`} x1={i * 44} y1="0" x2={i * 44} y2="240" />
          ))}
          {Array.from({ length: 6 }).map((_, i) => (
            <line key={`h${i}`} x1="0" y1={i * 48} x2="400" y2={i * 48} />
          ))}
        </g>
      );
    case 4:
      return (
        <g stroke={stroke} strokeWidth="2" fill="none">
          {[0, 1, 2, 3].map((i) => (
            <path
              key={i}
              d={`M -20 ${80 + i * 30} Q 60 ${46 + i * 30} 140 ${80 + i * 30} T 300 ${80 + i * 30} T 460 ${80 + i * 30}`}
            />
          ))}
        </g>
      );
    case 5:
      return (
        <g fill="none" stroke={stroke} strokeWidth="1.6">
          {Array.from({ length: 7 }).map((_, i) => (
            <path
              key={i}
              d={`M ${i * 60 - 20} 240 q 30 -120 90 -240`}
              strokeOpacity={0.5 + (i % 3) * 0.15}
            />
          ))}
        </g>
      );
    case 6:
      return (
        <g fill="rgba(255,255,255,0.09)">
          <polygon points="0,240 120,70 240,240" />
          <polygon points="170,240 300,100 430,240" />
          <circle cx="320" cy="50" r="22" fill={accent} opacity="0.25" />
        </g>
      );
    default:
      return (
        <g>
          <g fill="none" stroke={`hsl(${hue} 70% 62%)`} strokeOpacity="0.28" strokeWidth="3">
            <circle cx="330" cy="50" r="34" />
            <circle cx="330" cy="50" r="52" strokeDasharray="4 8" />
          </g>
          <g fill="rgba(255,255,255,0.08)">
            <rect x="-30" y="150" width="220" height="120" rx="20" transform="rotate(-12 60 200)" />
            <rect x="230" y="150" width="220" height="120" rx="20" transform="rotate(10 320 200)" />
          </g>
        </g>
      );
  }
}
