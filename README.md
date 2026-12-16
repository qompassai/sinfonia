# Sinfonia

**A symphony of GPUs.**

Sinfonia is a wireless GPU platform: many GPUs, hosts, and clients
orchestrated as one ensemble. A client process renders on a GPU it
never touches — Vulkan and OpenGL commands are remoted (Mesa Venus
and Zink), CUDA work runs through a shim scoped to named workloads
on NVIDIA hosts, and finished frames return over an NVENC / Quick
Sync encoded leg. One doctrine governs the platform: *simulation
stays local and deterministic; only rendering remotes.*

This repository holds the Rust crates of the platform. The host
daemon admits sessions through a deterministic decision — the
conductor's score is the session contract, and every component
reads from the same sheet.

## The `sinfonia` crate at 0.1.0

The contract core, and the whole of the 0.1.0 release:

- **Devices** — the device classes a host can offer (NVIDIA discrete
  and external, Intel integrated, AMD discrete, software) and the
  capabilities each class carries: CUDA, hardware encode, Vulkan
  remoting. Intel integrated GPUs are first-class light hosts and
  are never CUDA targets.
- **The codec ladder** — AV1, then HEVC, then the H.264 floor, and
  the host/client negotiation over it.
- **Sessions** — batch, interactive, and preview classes, and
  session requests that can only be built validated: frame
  dimensions and rates are checked once, at construction.
- **Admission** — a pure, deterministic function from host state and
  session request to a verdict: power-gating, the good-neighbour
  headroom floor (the host owner's interactive work always wins),
  interactive priority over batch, one interactive session per host,
  first-capable-device selection in host order, and codec
  negotiation with typed denial reasons.

Zero dependencies, no `unsafe` code, no clocks, no randomness, no
I/O in the decision path.

## The MCP face at 0.2.0

The library is unchanged — the contract core above is still the
whole vocabulary. 0.2.0 adds the fleet face: a `sinfonia` binary
that serves the contract as an MCP server (rmcp, modern era only,
2026-07-28; sessions open with `server/discover` and a legacy
`initialize` is refused with the typed `-32022` error). The tools
invent no operations — each is one contract surface:

- **Introspection** — `sinfonia_info` (identity, vocabulary, and
  every platform bound, read from the library), `sinfonia_device_classes`,
  `sinfonia_codec_ladder`.
- **Validation** — `sinfonia_device_validate` and
  `sinfonia_session_validate` run the contract's validating
  constructors; a rejection is the contract's own typed error.
- **Decision** — `sinfonia_codec_negotiate` (the ladder
  negotiation) and `sinfonia_admission_decide` (the deterministic
  admission verdict: admit naming device and codec, or deny
  naming the rule).

`server.json` and `.well-known/agent-card.json` are derived
artefacts, generated from the built server's live `tools/list`.

## Road ahead

The S0 spikes come first: the Sunshine/Moonlight return leg, the
Venus-over-socket forward leg, and the Cuttlefish Android leg, each
against a named gate. On those, the `sinfonia-*` component crates:
the host daemon (`hostd`), the wire protocol, and the client
front-ends.

## License

Apache-2.0. See [LICENSE](LICENSE).
