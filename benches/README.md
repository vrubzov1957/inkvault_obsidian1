# Foundation benchmarks

The generated benchmark vault is intentionally not committed. Produce it with `just fixture`, then run `just bench-core` and `just bench-search`.

Foundation target corpus: 20,000 Markdown notes, about 500 MiB text, 5,000 local image references, and one 5 MiB/100k-line large note. UI latency must be checked on a stable physical macOS machine rather than shared CI runners.
