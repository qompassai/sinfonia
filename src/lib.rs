//! # Sinfonia — a symphony of GPUs
//!
//! Sinfonia is the estate's wireless GPU platform layer: many GPUs,
//! hosts, and clients orchestrated as one ensemble. A client process
//! renders on a GPU it never touches — Vulkan and OpenGL commands are
//! remoted (Mesa Venus and Zink), CUDA work runs through a shim scoped
//! to named workloads on NVIDIA hosts, and finished frames return over
//! an NVENC / Quick Sync encoded leg. One doctrine governs the whole
//! platform: **simulation stays local and deterministic; only
//! rendering remotes.**
//!
//! This crate is the platform's contract core. It owns the vocabulary
//! every other Sinfonia component speaks:
//!
//! - [`device`] — the device classes a host can offer and the
//!   capabilities each class carries.
//! - [`codec`] — the frame-return codec ladder (AV1, then HEVC, then
//!   the H.264 floor) and the host/client negotiation over it.
//! - [`session`] — session classes and validated session requests.
//!   A [`SessionRequest`] can only be built through its validating
//!   constructor, so downstream code never re-checks bounds.
//! - [`admission`] — the deterministic admission decision: given a
//!   host state and a session request, admit (naming the device and
//!   codec) or deny with a typed reason. Pure, bounded, and free of
//!   clocks, randomness, and I/O, so every component — and every
//!   test — reaches the same verdict from the same inputs.
//!
//! The host daemon, wire protocols, and the S0 spike harnesses
//! (Sunshine/Moonlight return leg, Venus-over-socket forward leg,
//! Cuttlefish Android leg) build on these contracts in later
//! releases.
//!
//! [`SessionRequest`]: session::SessionRequest

#![forbid(unsafe_code)]

pub mod admission;
pub mod codec;
pub mod device;
pub mod error;
pub mod session;

pub use admission::{admit, Admission, DenyReason, HostState};
pub use codec::Codec;
pub use device::{Device, DeviceClass};
pub use error::ContractError;
pub use session::{SessionClass, SessionRequest};
