export type Origin = "seed" | "generated" | "uploaded";
export type Mode = "cf" | "hybrid" | "gen";

export interface Cover {
  hueA: number;
  hueB: number;
  pattern: number;
  glyph: string;
}

export interface Macros {
  kcal: number;
  protein: number;
  carbs: number;
  fat: number;
  fiber: number;
}

export interface Analysis {
  dishType: string;
  technique: string;
  dietKind: string;
  vegan: boolean;
  vegetarian: boolean;
  pescatarian: boolean;
  glutenFree: boolean;
  dairyFree: boolean;
  lowCarb: boolean;
  highProtein: boolean;
  macros: Macros;
  keyIngredients: string[];
  difficulty: string;
  estimated: boolean;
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
  source: string;
  sourceUrl: string;
  analysis: Analysis;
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
  exactCount: number;
  relaxedCount: number;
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
  uploaded: number;
  likes: number;
  tags: number;
}

export interface FilterOption {
  id: string;
  label: string;
  emoji: string;
}

export interface MacroBounds {
  kcal: number;
  protein: number;
  carbs: number;
  fat: number;
  time: number;
}

export interface FilterMeta {
  diets: FilterOption[];
  dishes: FilterOption[];
  techniques: FilterOption[];
  bounds: MacroBounds;
}

export interface Filters {
  diet: string;
  glutenFree: boolean;
  dairyFree: boolean;
  lowCarb: boolean;
  highProtein: boolean;
  maxTime: number;
  maxKcal: number;
  minProtein: number;
  maxCarbs: number;
  maxFat: number;
  dish: string;
  technique: string;
}

export function emptyFilters(): Filters {
  return {
    diet: "",
    glutenFree: false,
    dairyFree: false,
    lowCarb: false,
    highProtein: false,
    maxTime: 0,
    maxKcal: 0,
    minProtein: 0,
    maxCarbs: 0,
    maxFat: 0,
    dish: "",
    technique: "",
  };
}

export function activeFilterCount(filters: Filters): number {
  let count = filters.diet && filters.diet !== "any" ? 1 : 0;
  for (const key of [
    "glutenFree",
    "dairyFree",
    "lowCarb",
    "highProtein",
  ] as const) {
    if (filters[key]) count += 1;
  }
  for (const key of [
    "maxTime",
    "maxKcal",
    "minProtein",
    "maxCarbs",
    "maxFat",
  ] as const) {
    if (filters[key] > 0) count += 1;
  }
  if (filters.dish) count += 1;
  if (filters.technique) count += 1;
  return count;
}

export interface BootstrapResponse {
  users: UserSummary[];
  tags: TagInfo[];
  presets: string[];
  defaults: Defaults;
  stats: Stats;
  filters: FilterMeta;
}

export interface SessionResponse {
  token: string;
  user: UserSummary;
}

export interface UploadDraft {
  title: string;
  blurb: string;
  cuisine: string;
  servings: number;
  timeMin: number;
  ingredients: string[];
  steps: string[];
  diet: string[];
  tags: string[];
  hue?: number;
}

export interface UploadResponse {
  recipe: Recipe;
  analysis: Analysis;
  user: UserSummary;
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
