//! r/26_u7
//!
//! A handshake-scoped module for 1.26.70 retail, taken from upstream bedrock-crustaceans
//! (`crates/network/versions/v2259`, on a restructured `main` this fork has not been rebuilt
//! onto) and checked field by field against gophertunnel v1.26.70. On the login-to-`StartGame`
//! path, and for `TransferPlayer`, 2259 differs from 2225 in exactly four packets:
//!
//! - `NetworkSettingsPacket` gained a trailing `sctp_recovery_profile` byte;
//! - `ResourcePackStackPacket`'s trailing `include_editor_packs: bool` became
//!   `editor_pack_types: u8` (same width; 0 is the old `false`);
//! - `StartGamePacket`'s `ServerJoinInformation` gained an optional `ManagedChatJoinInfo`,
//!   and the `server_id`/`scenario_id`/`world_id` strings are in the wire's order;
//! - `TransferPlayerPacket` gained an optional trailing `TransferPlayerUiOptions`.
//!
//! and `ConnectionFailReason` gained `SessionRuntimeError = 151` through `BrokenData = 159`,
//! copied verbatim (gophertunnel v1.64.0 agrees), which only changes what a `Disconnect`
//! reason can be decoded as.
//!
//! Everything else is inherited from 2225/2216/2193, which is **wrong for the rest of the
//! protocol** (2259 also changed `PlayerAction`, `PlayerAuthInput`, `Text`, `PlaySound`,
//! `CommandOutput`, the virtual containers and more, and added data-store and music
//! packets). Replace this module with upstream's once the fork is rebuilt on upstream `main`.

pub mod enums;
pub mod packets;
