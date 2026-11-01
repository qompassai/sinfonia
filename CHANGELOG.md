# Changelog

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
