# Changelog

## [0.2.0] — 2026-12-08

The contract core, now with its fleet face. The library is
unchanged; everything below is the new `sinfonia` binary.

- MCP server (rmcp, modern era only, 2026-07-28) over stdio, with
  the fleet era guard: sessions open with `server/discover`; a
  legacy `initialize` is refused with the typed `-32022` error.
- Seven tools, one per contract surface: `sinfonia_info`,
  `sinfonia_device_classes`, `sinfonia_device_validate`,
  `sinfonia_codec_ladder`, `sinfonia_codec_negotiate`,
  `sinfonia_session_validate`, `sinfonia_admission_decide`.
  Validation tools return the contract's typed errors; admission
  returns the same deterministic verdict as `admission::admit`.
- `server.json` and `.well-known/agent-card.json` added as derived
  artefacts, generated from the built server's live `tools/list`.

## [0.1.0] — 2026-11-01

The contract core of the Sinfonia wireless GPU platform.

- Device classes and per-class capabilities (CUDA, hardware encode,
  Vulkan remoting), with validated device values.
- The frame-return codec ladder (AV1 > HEVC > H.264) and the
  host/client codec negotiation.
- Session classes (batch, interactive, preview) and session requests
  validated at construction: frame dimensions 16..=7680 × 16..=4320
  px, frame rates 1..=240.
- Deterministic host admission: power-gate, good-neighbour headroom
  floor, interactive priority, one interactive session per host,
  first-capable-device selection, codec negotiation, typed denial
  reasons.
