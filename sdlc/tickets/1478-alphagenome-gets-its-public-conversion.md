# 1478 — AlphaGenome gets its public conversion

Status: OPEN.

## Outcome

AlphaGenome has a public conversion function that takes the scoring request BioMCP sent and the streamed reply, and returns BioData's `AlphaGenomeValue` records with their `AlphaGenomeTrack` and `AlphaGenomeGene` metadata, without the fetch layer, with an arm in `biodata-convert-example` and a test against a synthetic stream.

## Why

Ticket 1459's review asked for it: the reply can only be decoded against its request (the scorer order and the requested variant), so the conversion takes both. Ticket 1452 was widened to take it and left it here, because it needs more than a module split.

## Starts from

- The gRPC message framing, the bounded zstd decompression (`grpc::decompress`), the `StreamDecoder` trait, `Limits` and `CodecError` live in the fetch crate, so `ScoreEnvelope` and `TensorStream` build only with fetch. Those pure decoding parts move to `biomcp-decode` (adding `zstd` to its allowed dependencies in the dependency ratchet), leaving connection and persistence in the fetch crate.
- The values are built from a `ScoreReply` in `biomcp-query` (`variant/alphagenome_page.rs`); that mapping moves to the adapters so the conversion and the live path share it.
- AlphaGenome replies are licensed and none is saved in the repository, so the test builds a synthetic stream from the provider's message types.

## Keeps

- Reply JSON; the scoring request bytes; every bound and deadline; builds with and without the fetch feature.

## Proof

- The conversion with its example arm and a synthetic-stream test; the no-fetch build and lint; the conversion example tests; the fast check; the docs check.
