# Grounding corpus

`real_recipes.json` is a curated slice of real recipe text embedded into the engine at compile
time. It is the seed corpus; the generator does not call a model or the network at runtime.

## Source and licence

- Dataset: [`Hieu-Pham/kaggle_food_recipes`](https://huggingface.co/datasets/Hieu-Pham/kaggle_food_recipes)
  on Hugging Face, a mirror of the Food.com recipes/ingredients dataset.
- Dataset-card tag: `license:cc-by-sa-3.0`.
- Each recipe keeps a `source` label ("Food.com via Kaggle") and a `sourceUrl` pointing at the
  dataset. Keep the attribution and share-alike terms if you redistribute the corpus.

## Selection

The slice contains 560 recipes with unique titles, balanced across cuisine, dish type and technique.
The selector script used to build it lives outside the repository (it reads the raw 13,501-row
dataset and the downloaded images), so the committed JSON is the reproducible artefact:

```text
/tmp/opencode/recipes/select_real.py
```

## Shape

```json
{
  "id": "real-0001",
  "title": "…",
  "blurb": "…",
  "cuisine": "italian",
  "dish": "pasta",
  "technique": "one-pan",
  "servings": 4,
  "timeMin": 35,
  "ingredients": ["…"],
  "steps": ["…"],
  "source": "Food.com via Kaggle",
  "sourceUrl": "https://huggingface.co/datasets/Hieu-Pham/kaggle_food_recipes"
}
```

At load time `engine/src/real.rs` parses the ingredients, derives diet/macros, keeps the curated
dish/technique labels, builds procedural covers, and exposes an ingredient co-occurrence graph
(`pair_support`) used by the generator to keep improvised combinations plausible.
