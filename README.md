# Simmer

**Collaborative filtering, with a generative safety net.**

A working prototype of a "generative collaborative filtering" recipe feed. Users are matched on
interest similarity. If enough neighbours clear the match threshold `x`, the feed is assembled from
their saves. If nobody clears it, Simmer does not show an empty state: it generates recipes from the
active user's own interests, with an explanation on every card.

Everything runs locally with zero model inference, zero external APIs, and zero network calls at
runtime. The engine is Rust; the UI is React + Vite; the corpus is seeded deterministically.

![route: generated](https://img.shields.io/badge/route-hybrid-c0392b) ![tests](https://img.shields.io/badge/tests-6%20passing-58765a) ![runtime deps](https://img.shields.io/badge/model%20inference-none-b8781f)

---

## Why this exists

Classic collaborative filtering has a hole: users with uncommon tastes, or no history at all, have
no qualified neighbours. The usual fixes are popularity fallbacks (generic) or a black-box
generative model (opaque, expensive, unrepeatable). Simmer explores a third option:

> When `N = { v : sim(u, v) ≥ x }` is empty, compose content from the active user's own interest
> vector, using a constrained recipe grammar. Show the routing decision on every card.

The result is a feed that degrades gracefully, stays explainable, and runs in milliseconds on a
laptop.

## What to look at

| Profile | Interests | Behaviour at `x = 0.45` |
| --- | --- | --- |
| **Maya Chen** | Italian, pasta, parmesan, comfort, weeknight | 24 neighbours clear `x` → collaborative feed, MMR-diversified |
| **Diego Ramírez** | Mexican, spicy, high-protein, quick | qualified neighbours → collaborative |
| **Nia Osei** | Filipino-Peruvian, gluten-free, low-carb, fermenting, ≤ 15 min | nobody clears `x` (best 30%) → **fully generated** |
| **New profile** | anything you pick | zero history; generation is the only possible source |

Nia is a true cold-start fixture: eight interests, zero saves, best neighbour 30%. The router debug
panel shows the similarity distribution, who cleared `x`, and how long generation took.

## Quick start

Requires Rust (stable) and Node 18+.

```bash
cd "Project 1"

# 1. Build the UI bundle and the server
make build

# 2. Run
make run
#   → http://127.0.0.1:3000
```

For live UI development (Vite on `:5173`, proxy to `:3000`):

```bash
make dev
```

Other targets:

```bash
make test    # cargo test --workspace (engine unit + routing + eval tests)
make install # cargo fetch + npm install
make clean   # remove target/, ui/dist, ui/node_modules
```

If `cargo` is not on your `PATH`, install it with rustup or prefix commands with `~/.cargo/bin/`.

## Architecture

```
engine/                 pure Rust, no I/O
  domain.rs             Recipe, User, Interest, Origin
  taxonomy.rs           ~113 ingredients, 18 cuisines, 11 formats, 158 tags
  generator.rs          deterministic recipe grammar + diet/time constraints + SVG covers
  seed.rs               560 seed recipes, 14 taste clusters, 200 users, 5 demo presets
  store.rs              in-memory state, IDF, likes, profiles
  recommend.rs          vectors, cosine, routing, CF + MMR, generation, provenance
  eval.rs               80/20 hold-out, retrieval + generation metrics, threshold sweep
  api_types.rs          camelCase DTOs shared with the UI
server/                 Axum HTTP API, serves ui/dist with SPA fallback
  persist.rs            JSON snapshot autosave (data/state.json)
ui/                     React 19 + TypeScript + Vite
  src/App.tsx           app shell, feed state, like/profile mutations
  src/components/       sidebar, masonry cards, recipe modal, debug panel, eval charts
scripts/dev.sh          Vite + Axum concurrently
```

No database. One process, one in-memory `Store`. Runtime state (generated recipes, saves,
profiles) is snapshotted to `data/state.json` once a second and restored on boot, so a restart
keeps the demo where you left it. `POST /api/reset` deletes the snapshot and rebuilds the
deterministic seed.

## How the feed is built

1. **Profile vector.** Each interest becomes a sparse vector entry. Weights are multiplied by an
   IDF term so rare tastes matter more than "chicken".
2. **Neighbours.** Cosine similarity to every other user. `sims` are ranked; the histogram is shown
   in the debug panel.
3. **Routing.** Qualified neighbours are `sim ≥ x`. In hybrid mode:
   - `|N| = 0` → every card generated from the active profile;
   - `|N| > 0` → CF cards first, generated cards fill the page;
   - enough CF cards → purely collaborative.
4. **CF scoring.** For each neighbour's liked item:
   `score += sim² · (1 + 0.06 · ln(1 + popularity))`, then MMR re-ranking penalises tag overlap
   against already-selected cards so the page is not twelve tomato pastas.
5. **Generation.** The grammar picks a format, cuisine and ingredients from the weighted profile,
   filters by diet/time constraints, then builds a title, blurb, steps, tags and a procedural SVG
   cover. Same seed → same recipe.
6. **Synthesis (optional).** One card is composed from the active profile plus the top two
   neighbours' interests, so the collaborative signal still reaches a partially cold-start feed.

Every card carries `reason.kind` (`collaborative`, `generated`, `synthesis`, `popular`) and a
human-readable sentence. Generated cards also record which tags they were built from.

## Offline evaluation

`<EvalPanel />` (or `POST /api/eval`) runs a deterministic evaluation:

- Each user's likes are split 80/20. The 20% hold-out is never used to build a feed.
- **Retrieval**: P@10, R@10, NDCG@10, hit rate and catalogue coverage for pure CF and hybrid.
  Pure generation reports zero by definition, because it creates new items instead of recovering
  saved ones.
- **Generation quality**: diet validity, profile relevance, diversity, duplicates and tag richness,
  scored on the same folds.
- **Threshold sweep**: `x = 0.1 … 0.9`, reporting cold-start rate and NDCG. As `x` rises, more users
  fall back to generation, so retrieval NDCG falls while the cold-start rate rises — the core
  trade-off the prototype is about.

Illustrative run at `x = 0.45`, 10 cards (numbers move slightly as generated recipes are written
back into the pool):

| mode | P@10 | R@10 | NDCG@10 | cold start |
| --- | --- | --- | --- | --- |
| pure CF | 21.0% | 69.3% | 0.669 | 2% |
| hybrid | 21.4% | 70.4% | 0.679 | 2% |
| generated | 0% | 0% | 0 | 2% |

| mode | diet validity | relevance | diversity |
| --- | --- | --- | --- |
| pure CF (seed items) | 74.5% | 17.0% | 70.1% |
| hybrid | 74.5% | 17.6% | 69.0% |
| generated | **100%** | 17.6% | 63.9% |

The trade-off is explicit: generation cannot "retrieve" held-out likes, but it satisfies the diet
and time constraints that seed recipes only accidentally satisfy.

## API

All payloads are camelCase. `POST /api/reset` restores the deterministic seed state.

| Method | Path | Purpose |
| --- | --- | --- |
| GET | `/api/health` | liveness |
| GET | `/api/bootstrap` | users, tags, presets, defaults, corpus stats |
| POST | `/api/reset` | rebuild seed corpus |
| GET | `/api/users/{id}/feed?threshold=0.45&mode=hybrid&seed=7&page=12&synthesis=true` | feed + debug + metrics |
| GET | `/api/users/{id}/neighbors?threshold=0.45` | similarity histogram and qualified neighbours |
| GET | `/api/users/{id}/saved` | the user's shelf, newest first |
| POST | `/api/users/{id}/likes` | `{ itemId, liked }` |
| PUT | `/api/users/{id}/profile` | `{ interests: [{ tag, weight }] }` |
| POST | `/api/users` | `{ name, interests }` → cold-start user |
| GET | `/api/metrics?userId=…&threshold=…` | corpus-level metrics |
| POST | `/api/eval?threshold=0.45&page=10` | hold-out evaluation report |

`mode` accepts `cf`, `hybrid`, `gen`. Generated recipes get IDs like `gen-u-maya-…` and are written
back into the corpus so later requests can like and re-rank them.

## Saving and sharing generated recipes

A generated card is **private to the cook it was composed for** until it is saved:

1. The generator writes the recipe into the shared corpus with `author = <user id>` and
   `origin = generated`, but nothing in the collaborative path can reach it yet — CF scores items
   through neighbour *likes*, and a fresh card has none. The popularity fallback also skips
   generated items with zero saves.
2. `POST /api/users/{id}/likes` with `{ itemId, liked: true }` is the publish step. It appends the
   id to that user's `liked` list, which is exactly the signal CF already consumes.
3. From the next feed request on, any user whose similarity to the author clears the threshold can
   receive it as a normal collaborative card. The card keeps `author = u-nia` and
   `origin = generated`, so the UI can say "Liked by Nia Osei · 100% interest match" and
   "composed for Nia Osei" in the modal.
4. The author's own `/saved` shelf returns the card with `reason = "Composed for you"`; a different
   user's shelf would say `"Composed for <author>"` if they save it too.

So no generated card is ever broadcast by generation alone: **generation is local, saving is the
publication event.** Unsaved cards stay in the corpus (and in the snapshot) but are unreachable
through recommendations. That also keeps the evaluation honest — generated items never contribute
false positives to the retrieval metrics.

Saving a *seed* recipe is just a bookmark; it was always public.

State is persisted as one JSON snapshot (`data/state.json`, override with `SIMMER_DATA=…`) written
atomically via `state.json.tmp` + rename. `/api/reset` removes the file and reseeds.

## Runtime logs

The server logs every API request plus one routing line per feed:

```text
[route] user=u-nia mode=hybrid x=0.45 seed=7 page=12 -> branch=generative qualified=0 cards=12 generated=12 gen_ms=5.38 total_ms=6.15
[http] GET /api/users/u-nia/feed?... -> 200 in 58.77 ms
```

Set `SIMMER_TRACE=1` to log each recipe as it is composed:

```bash
SIMMER_TRACE=1 cargo run -p simmer-server 2> simmer.log
```

```text
[generate] gen-u-nia-7-0 "White Fish Fillets & Tomatoes Skillet with Thick Yogurt" in 0.129 ms (attempt 1)
[generate] gen-u-nia-7-1 "White Fish Fillets Sandwich with Tomatoes & Tamari" in 0.089 ms (attempt 1)
...
[generate] gen-u-nia-7-0 reused (already in corpus)
```

Generation is per-request, not a pre-baked deck: the seed corpus starts at 560 recipes and 0
generated; one cold-start feed writes 12 new items (about 5 ms of grammar work) into the pool, so
the corpus becomes 572. Repeating the same `(user, seed)` reuses those IDs; a new seed composes a
new page. `POST /api/reset` drops back to 560 / 0. The `[http]` duration includes JSON
serialisation, which dominates in the debug build; the engine's own work is `total_ms`.

## Determinism

- Custom SplitMix64 PRNG; no `rand` dependency.
- The corpus, users and covers come from fixed seeds.
- Feed generation is keyed by `(user, request seed, index)`, so "Refresh feed" creates a new
  deterministic page rather than random noise.
- The same request twice returns byte-identical JSON (until likes change the state).

## Limitations / what this is not

- **Not a production recommender.** 200 users, 560 seed items, in-memory, single node.
- **Interest-only similarity.** No behavioural signals beyond saves, no implicit feedback.
- **Grammar, not a model.** Variety is bounded by the taxonomy; the generator cannot invent a truly
  novel technique. That is the deliberate trade for zero inference cost and explainability.
- **Held-out retrieval favours memorisation.** Seed clusters are dense, so CF scores are high and
  the cold-start rate at moderate thresholds is low; the sweep makes the failure mode visible at
  high thresholds and for niche profiles.
- **Generated items pollute later metrics** once written back into the pool. That is intended
  (a real system would index them), but it means eval numbers drift slightly across runs.

## Tests

```bash
make test
```

- `generator::tests::*` — determinism, diet constraints, non-empty ingredients/steps.
- `eval::tests::eval_runs_and_has_expected_shape` — report shape and NDCG bounds.
- `tests/routing.rs` — Maya clears `x = 0.45`; Nia does not, so the router must generate.

The routing test is the executable version of the prototype's core claim.
