export type Origin = "seed" | "generated";
export type Mode = "cf" | "hybrid" | "gen";

export interface Cover {
  hueA: number;
  hueB: number;
  pattern: number;
  glyph: string;
}

export interface Recipe {
  id: string;
  title: string;
  blurb: string;
  archetype: string;
  cuisine: string;
  diet: string[];
  timeMin: number;
  servings: number;
  ingredients: string[];
  steps: string[];
  tags: string[];
  origin: Origin;
  author: string;
  basedOn: string[];
  seed: number;
  cover: Cover;
}

export interface Interest {
  tag: string;
  weight: number;
}

export interface UserSummary {
  id: string;
  name: string;
  bio: string;
  interestCount: number;
  likeCount: number;
  preset: boolean;
}

export interface TagInfo {
  id: string;
  label: string;
  group: string;
  emoji: string;
}

export interface SourceUser {
  id: string;
  name: string;
  sim: number;
}

export interface CardReason {
  kind: "collaborative" | "generated" | "synthesis" | "popular" | string;
  text: string;
}

export interface FeedCard {
  recipe: Recipe;
  reason: CardReason;
  score: number;
  sources: SourceUser[];
  liked: boolean;
}

export interface NeighborInfo {
  id: string;
  name: string;
  sim: number;
  shared: string[];
}

export interface HistBucket {
  label: string;
  count: number;
}

export interface FeedDebug {
  bestSim: number;
  threshold: number;
  branch: string;
  qualifiedCount: number;
  qualified: NeighborInfo[];
  top: NeighborInfo[];
  histogram: HistBucket[];
  generatedCount: number;
  totalUsers: number;
  genMs: number;
  totalMs: number;
  note: string;
}

export interface Metrics {
  fallbackRate: number;
  avgBestSim: number;
  bestSim: number;
  qualifiedNeighbors: number;
  corpusSize: number;
  generatedCount: number;
  seedCount: number;
  coverage: number;
  tagCount: number;
  userCount: number;
  likeCount: number;
  avgLikes: number;
}

export interface FeedResponse {
  user: UserSummary;
  interests: Interest[];
  cards: FeedCard[];
  debug: FeedDebug;
  metrics: Metrics;
}

export interface SavedResponse {
  user: UserSummary;
  cards: FeedCard[];
}

export interface Defaults {
  threshold: number;
  mode: string;
  pageSize: number;
  synthesis: boolean;
}

export interface Stats {
  users: number;
  recipes: number;
  generated: number;
  likes: number;
  tags: number;
}

export interface BootstrapResponse {
  users: UserSummary[];
  tags: TagInfo[];
  presets: string[];
  defaults: Defaults;
  stats: Stats;
}

export interface RetrievalMetrics {
  mode: string;
  precision: number;
  recall: number;
  ndcg: number;
  hitRate: number;
  coverage: number;
}

export interface GenQuality {
  mode: string;
  validity: number;
  relevance: number;
  diversity: number;
  duplicates: number;
  avgTags: number;
}

export interface SweepPoint {
  threshold: number;
  fallbackRate: number;
  ndcg: number;
  coverage: number;
}

export interface EvalReport {
  users: number;
  holdoutLikes: number;
  pageSize: number;
  threshold: number;
  retrieval: RetrievalMetrics[];
  generation: GenQuality[];
  sweep: SweepPoint[];
  notes: string[];
  elapsedMs: number;
}
