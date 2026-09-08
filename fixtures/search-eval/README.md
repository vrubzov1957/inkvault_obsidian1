# InkVault search evaluation fixture

This fixture is the labelled lexical-search baseline introduced by Iteration 27 from `inkvault-smart-search-research-v2.md` and extended in the Iteration-28 follow-up with the canonical `gjhn` → `порт` layout-recovery case. Cyrillic corpus paths are stored as real Unicode paths; literal `#Uxxxx` path spellings are packaging errors, not fixture semantics.

`queries.jsonl` contains one JSON object per query with `id`, `class`, `query`, `relevant`, and `notes`. `relevant` paths are relative to `corpus/`. Zero-overlap semantic queries are deliberately labelled even though lexical S0–S4 is not expected to recover them; they prevent a later reranker from being misreported as semantic retrieval.

Required reporting groups are: exact filename, filename prefix, folder/path component, multi-term body, adjacent text, typo, RU/EN wrong layout, rare/technical identifier, mixed RU/EN, long-note tail, ambiguous correction, no-result, lexical-overlap paraphrase, and zero-overlap semantic recall.

For scale tests use the deterministic generator and benchmark example:

```text
cargo run -p inkvault-search-index --example generate_search_fixture -- /tmp/inkvault-20k 20000 26214
cargo run -p inkvault-search-index --example bench_search -- /tmp/inkvault-20k 60
cargo run -p inkvault-search-index --example generate_search_fixture -- /tmp/inkvault-50k 50000 512
cargo run -p inkvault-search-index --example generate_search_fixture -- /tmp/inkvault-100k 100000 512
cargo run -p inkvault-search-index --example generate_search_fixture -- /tmp/inkvault-200k 200000 512
```

The 20k/26,214-byte case is roughly the handbook ~500 MiB text axis. The 50k/100k/200k cases isolate file-count/cardinality with small notes. Run `bench_search` for each fixture and retain p50/p95/p99, index throughput, DB size, and external RSS measurements. These stress sizes are validation targets, not product guarantees.
