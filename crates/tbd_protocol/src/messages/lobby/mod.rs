//! Payloads for the `lobby.*` deterministic MP lobby inspection, slotting, and continue subsystem.

pub mod lobby_control;

pub use lobby_control::{
    LobbyContinueRequest, LobbyContinueResponse, LobbyGetStateRequest, LobbyPlayerEntry,
    LobbyRoleSlot, LobbySelectSlotRequest, LobbySelectSlotResponse, LobbySideState, LobbySlotRef,
    LobbySquadState, LobbyStateResponse,
};
