//! Unified ECS resource container shared across all runtime systems and transports.

use crate::resources::agent_host_state::create_agent_host;
use crate::resources::ask_ai_event_ring::AskAiEventRing;
use crate::resources::bridge_rpc_state::BridgeRpcState;
use crate::resources::chunk_transfer_store::ChunkTransferStore;
use crate::resources::engine_callbacks::CallbackBridge;
use crate::resources::external_tool_registry::ExternalToolRegistry;
use crate::resources::window_input::WindowInputBridge;
use crate::transport::loopback_http_server::LoopbackHttpServer;
use parking_lot::RwLock;
use std::path::PathBuf;
use tbd_agents::AgentHostHandle;
use tbd_protocol::wire::subsystem_namespaces::{
    SUBSYSTEM_AGENTS, SUBSYSTEM_AI_BRIDGE, SUBSYSTEM_ASSETS, SUBSYSTEM_ATTRIBUTES, SUBSYSTEM_CHUNK,
    SUBSYSTEM_CORE, SUBSYSTEM_DB, SUBSYSTEM_EDITOR, SUBSYSTEM_EXT, SUBSYSTEM_LOBBY, SUBSYSTEM_MENU,
    SUBSYSTEM_MOBILITY, SUBSYSTEM_SESSION, SUBSYSTEM_SETTINGS, SUBSYSTEM_TERRAIN, SUBSYSTEM_UI,
    SUBSYSTEM_VISION,
};
use tbd_storage::{CompositionStore, DbConfig, WorldTileCache};
use tbd_terrain::TerrainWorld;

/// Pure-Rust ECS world container owning all persistent stores, spatial terrain state,
/// ACP agent host, SQF bridge RPC queues, chunk staging, and the loopback HTTP server.
pub struct WorldResources {
    /// Extension semantic version exposed via `RVExtensionVersion` and `core.ping`.
    pub extension_version: String,
    /// Whether the full AI Bridge / Terrain / Mobility / Agents suite is enabled.
    pub ai_suite_enabled: bool,
    /// Root workspace directory for SQLite databases and terrain caches.
    pub root_dir: PathBuf,
    /// SQLite composition library store (`tbd_3den_tools.db`).
    pub composition_store: CompositionStore,
    /// Passive in-memory terrain elevation, obstacle SoA, and road tables.
    pub terrain_world: RwLock<TerrainWorld>,
    /// Per-world SQLite tile cache (`tbd_terrain_cache/<world>.db`).
    pub terrain_cache: WorldTileCache,
    /// Bidirectional SQF <-> Rust RPC coordinator and live 3DEN context.
    pub bridge_rpc: BridgeRpcState,
    /// Monotonic `"Ask AI"` long-poll event ring.
    pub ask_events: AskAiEventRing,
    /// External mod AI tools (`ext.*`) registered from SQF.
    pub external_tools: ExternalToolRegistry,
    /// Synchronous façade over `tbd_agents` ACP hubs & computer-wide session discovery.
    pub agent_host: AgentHostHandle,
    /// Bounded UTF-8 chunk staging store for `chunk.fetch`.
    pub chunks: ChunkTransferStore,
    /// Thread-safe Arma 3 `RVExtensionRegisterCallback` sink holder.
    pub callbacks: CallbackBridge,
    /// Thread-safe native window input sink for keyboard/mouse events on the hosting Arma 3 window.
    pub window_input: WindowInputBridge,
    /// Dynamically reconfigurable `127.0.0.1` HTTP/MCP/OpenAPI/JSON-RPC listener.
    pub http_server: LoopbackHttpServer,
}

impl WorldResources {
    /// Constructs a new [`WorldResources`] bundle using `db_config`.
    pub fn new(db_config: DbConfig, ai_suite_enabled: bool) -> Self {
        let root_dir = db_config.root_dir.clone();
        let composition_store = CompositionStore::new(db_config);
        let callbacks = CallbackBridge::new();
        let bridge_rpc = BridgeRpcState::new(callbacks.clone());
        let terrain_cache = WorldTileCache::new(&root_dir);
        let agent_host = create_agent_host(&root_dir, callbacks.clone());

        Self {
            extension_version: env!("CARGO_PKG_VERSION").to_string(),
            ai_suite_enabled,
            root_dir,
            composition_store,
            terrain_world: RwLock::new(TerrainWorld::default()),
            terrain_cache,
            bridge_rpc,
            ask_events: AskAiEventRing::new(),
            external_tools: ExternalToolRegistry::new(),
            agent_host,
            chunks: ChunkTransferStore::new(),
            callbacks,
            window_input: WindowInputBridge::new(),
            http_server: LoopbackHttpServer::new(),
        }
    }

    /// Returns the sorted list of active subsystem namespace identifiers.
    pub fn registered_subsystems(&self) -> Vec<String> {
        let mut out = vec![
            SUBSYSTEM_CORE.to_string(),
            SUBSYSTEM_CHUNK.to_string(),
            SUBSYSTEM_DB.to_string(),
        ];
        if self.ai_suite_enabled {
            out.extend([
                SUBSYSTEM_AI_BRIDGE.to_string(),
                SUBSYSTEM_TERRAIN.to_string(),
                SUBSYSTEM_MOBILITY.to_string(),
                SUBSYSTEM_EDITOR.to_string(),
                SUBSYSTEM_ASSETS.to_string(),
                SUBSYSTEM_VISION.to_string(),
                SUBSYSTEM_SESSION.to_string(),
                SUBSYSTEM_UI.to_string(),
                SUBSYSTEM_LOBBY.to_string(),
                SUBSYSTEM_MENU.to_string(),
                SUBSYSTEM_SETTINGS.to_string(),
                SUBSYSTEM_ATTRIBUTES.to_string(),
                SUBSYSTEM_AGENTS.to_string(),
                SUBSYSTEM_EXT.to_string(),
            ]);
        }
        out.sort();
        out
    }
}

impl Drop for WorldResources {
    fn drop(&mut self) {
        self.http_server.stop();
        self.agent_host.shutdown();
    }
}
