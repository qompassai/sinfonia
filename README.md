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

## Road ahead

The S0 spikes come first: the Sunshine/Moonlight return leg, the
Venus-over-socket forward leg, and the Cuttlefish Android leg, each
against a named gate. On those, the `sinfonia-*` component crates:
the host daemon (`hostd`), the wire protocol, and the client
front-ends.

## License

Apache-2.0. See [LICENSE](LICENSE).
