# Simmer

**Collaborative filtering, with a generative safety net.**

A working prototype of a "generative collaborative filtering" recipe feed. Users are matched on
interest similarity. If enough neighbours clear the match threshold `x`, the feed is assembled from
their saves. If nobody clears it, Simmer does not show an empty state: it generates recipes from the
active user's own interests, with an explanation on every card.

Everything runs locally with zero model inference, zero external APIs, and zero network calls at
runtime. The engine is Rust; the UI is React + Vite; the seed corpus is a curated slice of real
recipe text embedded at build time.

Since the first prototype it also has: diet/macro/time **feed filters**, an **analysis engine** that
infers dish type, technique, dietary flags and per-serving macros from ingredient text, **user
uploads** (shared publicly, analysed the same way), a **community kitchen** browser, and
**passwordless sign-in** for hosting an alpha with friends.

![route: hybrid](https://img.shields.io/badge/route-hybrid-c0392b) ![tests](https://img.shields.io/badge/tests-31%20passing-58765a) ![runtime deps](https://img.shields.io/badge/model%20inference-none-b8781f)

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

The app opens on a sign-in screen. Pick one of the demo cooks (or create a profile) — there is no
password, just identity. After that you land on the feed.

To host it for friends, see [Deploying for alpha](#deploying-for-alpha).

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
  domain.rs             Recipe, User, Interest, Origin, Analysis
  taxonomy.rs           ~113 ingredients, 18 cuisines, 13 formats, 159 tags, filter metadata
  generator.rs          deterministic recipe grammar + diet/time/filter constraints + SVG covers
  analysis.rs           ingredient parsing, nutrition table, dish/technique/diet inference, uploads
  filters.rs            diet/macro/time/dish/technique filter model + matches/relaxations
  real.rs               embedded 560-recipe grounding slice + ingredient co-occurrence graph
  seed.rs               real recipe seed corpus, 14 taste clusters, 200 users, 5 demo presets
  store.rs              in-memory state, IDF, likes, profiles, uploads, sessions, snapshot
  recommend.rs          vectors, cosine, routing, CF + MMR, generation, provenance (filter-aware)
  eval.rs               80/20 hold-out, retrieval + generation metrics, threshold sweep
  api_types.rs          camelCase DTOs shared with the UI (filters, sessions, uploads)
server/                 Axum HTTP API, serves ui/dist with SPA fallback
  persist.rs            JSON snapshot autosave (data/state.json)
ui/                     React 19 + TypeScript + Vite
  src/App.tsx           app shell, session gate, feed state, filters, uploads
  src/components/       login, sidebar + filters, cards, recipe modal, upload/community/saved modals
scripts/dev.sh          Vite + Axum concurrently
Dockerfile              multi-stage UI + Rust build, data volume
docker-compose.yml      one-command alpha deployment
```

No database. One process, one in-memory `Store`. Runtime state (generated recipes, uploads, saves,
custom profiles, sessions, counters) is snapshotted to `data/state.json` once a second and restored
on boot, so a restart keeps the demo where you left it. `POST /api/reset` deletes the snapshot and
rebuilds the deterministic seed.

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

Every card carries `reason.kind` (`collaborative`, `generated`, `synthesis`, `popular`, `relaxed`)
and a human-readable sentence. Generated cards also record which tags they were built from.

## Grounded recipe corpus

The 560 seed recipes are not invented by the grammar. `engine/data/real_recipes.json` is a curated
slice of real recipe text embedded at compile time (`engine/src/real.rs`). At build time the engine
turns each row into a normal `Recipe`: it parses the ingredient lines, derives diet/macros, keeps the
curated cuisine/dish/technique labels, assigns a procedural cover, and records provenance in
`source` / `sourceUrl`.

- **Source:** Food.com recipe text distributed as the
  [`Hieu-Pham/kaggle_food_recipes`](https://huggingface.co/datasets/Hieu-Pham/kaggle_food_recipes)
  dataset on Hugging Face (dataset card tag: `license:cc-by-sa-3.0`).
- **Selection:** 560 recipes balanced across cuisines, dish types and techniques with unique titles;
  the reproducible selector is `/tmp/opencode/recipes/select_real.py` (kept outside the repo because
  it points at the raw 13,501-row dataset).
- **Attribution:** recipe cards in the UI expose a "grounded" badge and the modal shows the source
  and dataset link. If you reuse this corpus, keep the CC BY-SA 3.0 attribution and share-alike
  terms in mind.
- **No runtime network:** the JSON is compiled into the binary. There is no model call, no recipe
  API call and no dataset fetch when the server runs.

The generator still improvises ingredient combinations (the mulberry-style guessing is deliberate),
but every new ingredient must co-occur with an already chosen ingredient somewhere in the real
corpus. `real::pair_support("garlic", "oliveoil")` is the support lookup; if no candidate is
supported, the picker falls back to the unrestricted list so a page never stalls. That keeps
composed cards plausible—garlic with olive oil—without turning them into copies of the seeds.

Synthetic seed generation remains only as a deterministic top-up if the embedded slice is ever
shorter than 560 recipes.

## Filters

The sidebar exposes a filter model that applies to **both** borrowed and generated cards, so a
filtered feed never has to fall back to unfiltered content:

| Filter | Field | Notes |
| --- | --- | --- |
| Diet | `diet` | `any`, `vegan`, `vegetarian`, `pescatarian`, `non-veg` |
| Free-from | `glutenFree`, `dairyFree` | implied by declared upload diets |
| Macros (per serving) | `maxKcal`, `minProtein`, `maxCarbs`, `maxFat` | `0` means unset |
| Time | `maxTime` | minutes; `0` means unset |
| Dish | `dish` | `skillet`, `bowl`, `traybake`, `soup`, `salad`, `wrap`, `pasta`, `noodles`, `curry`, `stew`, `sandwich`, `grill`, `bake` |
| Technique | `technique` | `sheet-pan`, `one-pan`, `grilling`, `baking`, `slow-cook`, `steaming`, `fermenting`, `no-cook`, `meal-prep` |
| Diet shortcuts | `lowCarb`, `highProtein` | macro-threshold presets |

Filters ride along as query params on `/feed` and `/community`. In the generator they become hard
constraints on diet, time and dish, and soft re-scoring for technique/macros; in CF they filter
candidate items. The active filter set is echoed in the feed header, and clearing it restores the
default routing.

### Over-constrained filters still return a feed

A filter combination such as vegan + grill + 1 minute + 55 g protein + 1 g fat is mathematically
unsatisfiable for the corpus. Instead of an empty page, the feed guarantees at least three results:

1. **Exact cards first.** Every card that is not labelled relaxed satisfies *all* active filters.
   Generated slots are left empty rather than leaking a card that contradicts a filter.
2. **Progressive relaxation.** If fewer than three exact cards exist, the engine borrows real
   recipes under looser filter sets in a fixed order: macro sliders → low-carb/high-protein flags →
   max time → technique → dish → gluten/dairy → diet (last).
3. **Near-match labels.** Every borrowed card gets `reason.kind = "relaxed"` and a sentence such as
   "Near match — relaxes ≤ 120 kcal, ≥ 55 g protein". The feed note names the relaxed constraints,
   and `exactCount` / `relaxedCount` are exposed in the debug payload.

So the UI can always show a full-looking page, while the user is never told a steak is a 120 kcal
vegan grill.

## Analysis: dish, technique, macros

`engine::analysis` reads a recipe (seeded or uploaded) and derives:

- **Dish type** — from the archetype plus ingredient/method signals (`salad`, `soup`, `stew`, …).
- **Technique** — `sheet-pan`, `one-pan`, `grilling`, `baking`, `slow-cook`, `steaming`, `raw`, …
- **Diet flags** — vegan / vegetarian / pescatarian, gluten-free, dairy-free, low-carb, high-protein,
  with explicit declared diets on uploads taking precedence over inference.
- **Per-serving macros** — kcal, protein, carbs, fat, fibre, computed from a small per-100 g
  nutrition table and the parsed quantities (`400 g`, `1 lb`, `2 tbsp`, `1 tin`, `2 cloves`, …),
  divided by the recipe's servings.
- **Key ingredients and difficulty** — used for the "engine read" panel and the modal.

Diet inference scans every ingredient line, even when the line also matches a known taxonomy
ingredient: "a can of tuna in olive oil" is matched to olive oil for nutrition, but the word *tuna*
still makes the recipe pescatarian. Matching is word-based, so `eggplant` is not an egg, `peeled` is
not an eel, `graham` is not ham, and `oyster mushrooms` are not seafood. Plant milks and butters
(`coconut milk`, `peanut butter`) are excluded from dairy detection. Common imperial units (`oz`,
`lb`, `pint`, `quart`) and per-line animal/fish/dairy flag profiles keep upload macros sane: "1 lb
flank steak" is no longer estimated as 5 g of protein.

Every seed recipe is calculated at compile/load time, so the numbers are available for the whole
corpus without recomputing at request time. `POST /api/recipes/analyze` exposes the same result for
a draft, which is what powers the live preview in the upload form. Quantities are estimates, not lab
measurements.

## Sharing your own recipes

Signed-in cooks can open **Share recipe** and paste a title, ingredients (one per line), method and
optional declared diets. While they type, the form calls `/api/recipes/analyze` (debounced) and shows
the inferred dish, technique, diet and macros; on submit, `POST /api/users/{id}/recipes` validates the
draft, runs the same analysis, stores it with `origin = uploaded`, and makes it public immediately.

Uploads behave differently from generated cards on purpose:

- Generated cards are private until saved (see below); uploads are **public at creation** and show up
  in `/api/community` newest-first.
- They enter collaborative filtering like any shared item, so cooks with similar taste can receive
  them.
- `Stats.uploaded` counts them separately, and the community browser reports uploads vs. seeded items.

The **Community** modal lists the corpus filtered by the active filters. Opening a community card
uses the normal recipe modal, including the engine read; saving it adds it to your shelf.

## Passwordless sign-in

This is an alpha identity layer, not real authentication:

1. `POST /api/auth/login` with `{ identifier }` — an id, name or slug — finds the user and issues a
   random session token. The token is stored in the snapshot alongside the user index.
2. The UI keeps `{ token, userId }` in `localStorage`, sends `Authorization: Bearer <token>` (or
   `x-simmer-token`) on mutations, and validates it with `GET /api/auth/me` on load.
3. `POST /api/auth/logout` drops the session. Likes, profile edits and uploads require a token that
   matches the `{id}` in the path, so you cannot mutate another cook's shelf by guessing an id.

**Do not treat this as security.** Anyone can log in as any existing handle, and tokens are bearer
strings in a JSON file. It is enough to keep an alpha's friends from accidentally editing each
other's profiles in a demo.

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
| pure CF | 21.4% | 70.5% | 0.690 | 2% |
| hybrid | 21.6% | 71.1% | 0.704 | 2% |
| generated | 0% | 0% | 0 | 2% |

| mode | diet validity | relevance | diversity |
| --- | --- | --- | --- |
| pure CF (seed items) | 62.8% | 17.7% | 78.3% |
| hybrid | 64.0% | 18.2% | 77.3% |
| generated | **100%** | 17.2% | 65.6% |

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
| POST | `/api/users/{id}/likes` | `{ itemId, liked }` — needs a matching token |
| PUT | `/api/users/{id}/profile` | `{ interests: [{ tag, weight }] }` — needs a matching token |
| POST | `/api/users/{id}/recipes` | `UploadDraft` → analysed, public upload — needs a matching token |
| POST | `/api/users` | `{ name, interests }` → cold-start user |
| POST | `/api/auth/login` | `{ identifier }` → session token + user summary |
| GET | `/api/auth/me` | validate the bearer token |
| POST | `/api/auth/logout` | drop the session |
| POST | `/api/recipes/analyze` | `UploadDraft` → `Analysis` (dish, technique, macros, diet) |
| GET | `/api/community?limit=48&diet=…&maxKcal=…` | public corpus, newest uploads first, filtered |
| GET | `/api/metrics?userId=…&threshold=…` | corpus-level metrics |
| POST | `/api/eval?threshold=0.45&page=10` | hold-out evaluation report |

Feed and community filters use the same query names as the UI model (`diet`, `glutenFree`,
`lowCarb`, `maxTime`, `maxKcal`, `minProtein`, `maxCarbs`, `maxFat`, `dish`, `technique`).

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
atomically via `state.json.tmp` + rename. Snapshot `v2` also carries uploads, sessions and the upload
counter; `v1` files are loaded and backfilled (analysis is derived for every recipe). `/api/reset`
removes the file and reseeds.

## Deploying for alpha

The repo ships a multi-stage `Dockerfile` (Node builds the UI, Rust builds the server, the runtime
image is Debian slim) and a `docker-compose.yml` that mounts a named volume at `/data`.

```bash
# build + run on http://localhost:8080
docker compose up --build -d

# logs
docker compose logs -f simmer

# stop, keeping the snapshot volume
docker compose down

# stop and wipe generated recipes / uploads / profiles
docker compose down -v
```

The container listens on `0.0.0.0:3000` and is published on `SIMMER_PORT` (default `8080`). Behind a
reverse proxy, forward to that port; the app is a single SPA plus `/api`, so no websockets or extra
services are needed.

Configuration (all optional):

| Variable | Default | Purpose |
| --- | --- | --- |
| `HOST` / `SIMMER_HOST` | `127.0.0.1` (image sets `0.0.0.0`) | bind address |
| `PORT` / `SIMMER_PORT` | `3000` | bind port |
| `SIMMER_DATA` | `data/state.json` (image: `/data/state.json`) | snapshot file |
| `SIMMER_UI` | `<repo>/ui/dist` (image: `/app/ui/dist`) | static bundle directory |
| `SIMMER_TRACE` | unset | log every generated recipe |

Persist the `/data` volume, otherwise uploads and sessions vanish on redeploy. The snapshot is
single-writer: run **one** replica. There is no database, no migration path and no auth beyond the
token handshake — this is sized for a handful of friends, not a public launch.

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
- **Curated corpus, not the whole web.** The 560 real recipes are a balanced slice of one Food.com
  dataset. Coverage is uneven (for example, no Ethiopian recipes and only a handful of West African
  ones), and the one-line blurbs are generated descriptions of the real ingredient lists.
- **Source licence.** Seed text comes from a CC BY-SA 3.0 dataset; attribution is carried on every
  grounded card and in this README. Keep the share-alike terms if you redistribute the corpus.
- **Estimated nutrition.** Macros come from a small per-100 g table and parsed quantities; imperial
  units and common animal/dairy words are handled, but brand-specific products and unusual units
  will still be off. There is no image or language model anywhere.
- **Identity, not authentication.** Passwordless tokens are for a friends-and-family alpha only.
- **One writer.** The JSON snapshot is atomically replaced by a single process; do not scale it
  horizontally.

## Tests

```bash
make test
```

- `generator::tests::*` — determinism, diet constraints, non-empty ingredients/steps.
- `filters::tests::*` — default filters match everything; diet filters are strict.
- `real::tests::*` — embedded corpus size/uniqueness/provenance, co-occurrence graph, and a guard
  that animal ingredients never produce a vegan classification.
- `analysis` / upload tests — quantity parsing (including imperial units), inferred dish/technique,
  vegan and declared diets, plant-milk lookalikes, steak macro estimation.
- `store::tests::*` — user lookup, sessions and upload counters.
- `eval::tests::eval_runs_and_has_expected_shape` — report shape and NDCG bounds.
- `tests/routing.rs` — Maya clears `x = 0.45`; Nia does not, so the router must generate.
- `tests/sharing.rs` — snapshot round-trip and cross-user reachability of saved generated cards.
- `tests/features.rs` — filtered generation (including non-veg overriding a plant-forward profile),
  high-protein filtering, filter-keyed generation under a shared seed, the minimum-results safety net
  with labelled near matches, grounded seed corpus, public uploads, session persistence through a
  snapshot, filter serialisation, and unchanged cold-start routing.

The routing test is the executable version of the prototype's core claim.
