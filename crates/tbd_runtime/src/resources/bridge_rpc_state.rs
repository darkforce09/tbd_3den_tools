//! Bidirectional SQF <-> Rust RPC state, live 3DEN context cache, vehicle physics cache,
//! and modset Sweet Markers table cache.

use crate::resources::engine_callbacks::CallbackBridge;
use parking_lot::{Condvar, Mutex, RwLock};
use serde_json::{Value, json};
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tbd_protocol::messages::ai_bridge::{
    BridgeCompleteRequest, BridgeConfigureRequest, BridgeStatusResponse, DEFAULT_BRIDGE_PORT,
    PendingSqfRpc,
};
use tbd_protocol::messages::editor::{EditorContextSnapshot, FocusZone};
use tbd_protocol::messages::mobility::VehiclePhysicsSpec;
use tbd_protocol::messages::session_control::SessionMode;
use tbd_protocol::{ErrorCode, PROTOCOL_VERSION, ProtocolError};
use tbd_sweet_markers::SweetMarkerTables;

const MAX_PENDING_JOBS: usize = 64;

struct JobWaiter {
    done: Mutex<Option<BridgeCompleteRequest>>,
    cv: Condvar,
}

struct BridgeInner {
    enabled: bool,
    configured_port: u16,
    bound_port: Option<u16>,
    instance_id: String,
    resolved_rpt_path: Option<PathBuf>,
    webhook_url: Option<String>,
    poll_count: u64,
    last_poll: Option<Instant>,
    next_job_id: u64,
    pending_jobs: VecDeque<PendingSqfRpc>,
    waiters: HashMap<String, Arc<JobWaiter>>,
    context: Option<EditorContextSnapshot>,
    explicit_focus_zone: Option<FocusZone>,
    overlay_safeguard_active: bool,
}

/// Shared state coordinating main-thread SQF RPC calls, live 3DEN context, and dynamic caches.
pub struct BridgeRpcState {
    callbacks: CallbackBridge,
    inner: Mutex<BridgeInner>,
    vehicle_specs: RwLock<HashMap<String, VehiclePhysicsSpec>>,
    swt_tables: RwLock<Option<SweetMarkerTables>>,
}

impl BridgeRpcState {
    /// Creates a new [`BridgeRpcState`] linked to `callbacks`.
    pub fn new(callbacks: CallbackBridge) -> Self {
        Self {
            callbacks,
            inner: Mutex::new(BridgeInner {
                enabled: true,
                configured_port: DEFAULT_BRIDGE_PORT,
                bound_port: None,
                instance_id: format!("pid_{}", std::process::id()),
                resolved_rpt_path: None,
                webhook_url: None,
                poll_count: 0,
                last_poll: None,
                next_job_id: 1,
                pending_jobs: VecDeque::new(),
                waiters: HashMap::new(),
                context: None,
                explicit_focus_zone: None,
                overlay_safeguard_active: true,
            }),
            vehicle_specs: RwLock::new(HashMap::new()),
            swt_tables: RwLock::new(None),
        }
    }

    /// Updates bridge configuration (`enabled`, `port`, `webhook_url`, `instance_id`) and returns `(enabled, port)`.
    pub fn update_config(
        &self,
        req: &BridgeConfigureRequest,
    ) -> Result<(bool, u16), ProtocolError> {
        if let Some(ref url) = req.webhook_url {
            let trimmed = url.trim();
            if !trimmed.is_empty()
                && !trimmed.starts_with("http://127.0.0.1:")
                && !trimmed
                    .to_ascii_lowercase()
                    .starts_with("http://localhost:")
            {
                return Err(ProtocolError::new(
                    ErrorCode::InvalidArguments,
                    "webhook_url must target http://127.0.0.1:<port> or http://localhost:<port>",
                ));
            }
        }
        let mut g = self.inner.lock();
        g.enabled = req.enabled;
        g.configured_port = req.port;
        if let Some(ref id) = req.instance_id {
            let trimmed = id.trim();
            if !trimmed.is_empty() && g.instance_id != trimmed {
                g.instance_id = trimmed.to_string();
                g.resolved_rpt_path = None;
            }
        }
        g.webhook_url = req
            .webhook_url
            .as_ref()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        Ok((g.enabled, g.configured_port))
    }

    /// Returns the process-unique instance identifier for this Arma 3 process.
    pub fn instance_id(&self) -> String {
        self.inner.lock().instance_id.clone()
    }

    /// Returns the cached resolved `.rpt` file path for this instance, if discovered.
    pub fn resolved_rpt_path(&self) -> Option<PathBuf> {
        self.inner.lock().resolved_rpt_path.clone()
    }

    /// Caches the resolved `.rpt` file path for this instance.
    pub fn set_resolved_rpt_path(&self, path: Option<PathBuf>) {
        self.inner.lock().resolved_rpt_path = path;
    }

    /// Returns the currently configured local loopback webhook URL, if any.
    pub fn webhook_url(&self) -> Option<String> {
        self.inner.lock().webhook_url.clone()
    }

    /// Records the actual TCP port bound by [`crate::transport::LoopbackHttpServer`].
    pub fn set_bound_port(&self, port: Option<u16>) {
        self.inner.lock().bound_port = port;
    }

    /// Returns the currently bound loopback TCP port, or configured port if not yet bound.
    pub fn active_port(&self) -> u16 {
        let g = self.inner.lock();
        g.bound_port.unwrap_or(g.configured_port)
    }

    /// Returns `true` when SQF has polled or pushed context within the last 3.5 seconds.
    pub fn is_eden_live(&self) -> bool {
        let g = self.inner.lock();
        g.last_poll
            .is_some_and(|t| t.elapsed() <= Duration::from_millis(3500))
    }

    /// Builds a structured [`BridgeStatusResponse`].
    pub fn status_snapshot(
        &self,
        extension_version: &str,
        terrain_world: &str,
        terrain_world_size: f64,
        terrain_tiles_cached: usize,
        subsystems: Vec<String>,
    ) -> BridgeStatusResponse {
        let g = self.inner.lock();
        let age_ms = g.last_poll.map(|t| t.elapsed().as_millis() as u64);
        let eden_live = age_ms.is_some_and(|ms| ms <= 3500);
        let mode = classify_session_mode(eden_live, g.context.as_ref());
        let (
            is_3den,
            is_preview,
            is_server,
            is_multiplayer,
            client_owner,
            active_display_idds,
            world_name,
            world_size_m,
            mission_name,
        ) = if let Some(ref ctx) = g.context {
            (
                ctx.is_3den,
                ctx.is_preview,
                ctx.is_server,
                ctx.is_multiplayer,
                ctx.client_owner,
                ctx.active_display_idds.clone(),
                if ctx.world_name.is_empty() {
                    terrain_world.to_string()
                } else {
                    ctx.world_name.clone()
                },
                if ctx.world_size_m > 0.0 {
                    ctx.world_size_m
                } else {
                    terrain_world_size
                },
                ctx.mission_name.clone(),
            )
        } else {
            (
                false,
                false,
                false,
                false,
                0,
                Vec::new(),
                terrain_world.to_string(),
                terrain_world_size,
                String::new(),
            )
        };

        BridgeStatusResponse {
            ok: true,
            extension_version: extension_version.to_string(),
            protocol_version: PROTOCOL_VERSION,
            server_running: g.bound_port.is_some(),
            port: g.bound_port.unwrap_or(g.configured_port),
            instance_id: g.instance_id.clone(),
            pid: std::process::id(),
            mode,
            eden_live,
            is_3den,
            is_preview,
            is_server,
            is_multiplayer,
            client_owner,
            active_display_idds,
            world_name,
            world_size_m,
            mission_name,
            poll_count: g.poll_count,
            last_poll_age_ms: age_ms,
            terrain_tiles_cached,
            subsystems,
        }
    }

    /// Pops the next queued SQF RPC job during `ai_bridge.poll` and updates the live heartbeat.
    pub fn poll_next_job(&self) -> Option<PendingSqfRpc> {
        let mut g = self.inner.lock();
        g.last_poll = Some(Instant::now());
        g.poll_count += 1;
        g.pending_jobs.pop_front()
    }

    /// Completes an in-flight SQF RPC job (`ai_bridge.complete`) and wakes its waiting caller.
    pub fn complete_job(&self, completion: BridgeCompleteRequest) -> bool {
        let waiter = {
            let mut g = self.inner.lock();
            g.last_poll = Some(Instant::now());
            g.waiters.remove(&completion.request_id)
        };
        if let Some(w) = waiter {
            *w.done.lock() = Some(completion);
            w.cv.notify_all();
            true
        } else {
            false
        }
    }

    /// Enqueues a main-thread SQF RPC job, emits an immediate `CallbackBridge` wakeup,
    /// and blocks up to `timeout` waiting for `ai_bridge.complete`.
    pub fn call_sqf(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, ProtocolError> {
        let (req_id, waiter) = {
            let mut g = self.inner.lock();
            let live_recently = g
                .last_poll
                .is_some_and(|t| t.elapsed() <= Duration::from_secs(6));
            if !live_recently && !self.callbacks.is_registered() {
                return Err(ProtocolError::new(
                    ErrorCode::SubsystemUnavailable,
                    format!(
                        "live Arma 3 bridge connection required for '{method}', but SQF bridge is not active"
                    ),
                ));
            }
            if g.pending_jobs.len() >= MAX_PENDING_JOBS {
                return Err(ProtocolError::new(
                    ErrorCode::InternalError,
                    "SQF RPC queue is full",
                ));
            }
            let id = format!("sqf_{}", g.next_job_id);
            g.next_job_id += 1;
            let waiter = Arc::new(JobWaiter {
                done: Mutex::new(None),
                cv: Condvar::new(),
            });
            g.pending_jobs.push_back(PendingSqfRpc {
                request_id: id.clone(),
                method: method.to_string(),
                params,
            });
            g.waiters.insert(id.clone(), waiter.clone());
            (id, waiter)
        };

        let _ = self.callbacks.send_event(
            "ai_bridge.wakeup",
            json!({ "request_id": req_id }),
            Some(req_id.clone()),
        );

        let deadline = Instant::now() + timeout;
        let mut done_guard = waiter.done.lock();
        while done_guard.is_none() {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            let _ = waiter.cv.wait_for(&mut done_guard, deadline - now);
        }

        if let Some(res) = done_guard.take() {
            if res.ok {
                Ok(res.data)
            } else {
                Err(ProtocolError::new(
                    ErrorCode::InternalError,
                    res.error
                        .unwrap_or_else(|| format!("SQF RPC '{method}' failed")),
                ))
            }
        } else {
            let mut g = self.inner.lock();
            g.waiters.remove(&req_id);
            g.pending_jobs.retain(|j| j.request_id != req_id);
            Err(ProtocolError::new(
                ErrorCode::SubsystemUnavailable,
                format!("timed out waiting for 3DEN main thread to execute '{method}'"),
            ))
        }
    }

    /// Stores the latest live [`EditorContextSnapshot`] pushed from 3DEN.
    pub fn push_context(&self, mut ctx: EditorContextSnapshot) {
        let mut g = self.inner.lock();
        g.last_poll = Some(Instant::now());
        if ctx.focus_zone.is_none() {
            ctx.focus_zone = g.explicit_focus_zone.clone();
        } else {
            g.explicit_focus_zone = ctx.focus_zone.clone();
        }
        if ctx.effective_zone.is_none() {
            ctx.effective_zone = ctx.focus_zone.clone();
        }
        g.context = Some(ctx);
    }

    /// Reads the cached [`EditorContextSnapshot`], if any.
    pub fn latest_context(&self) -> Option<EditorContextSnapshot> {
        self.inner.lock().context.clone()
    }

    /// Sets or clears the explicit [`FocusZone`] in Rust state (and inside cached context).
    pub fn set_explicit_focus_zone(&self, zone: Option<FocusZone>) {
        let mut g = self.inner.lock();
        g.explicit_focus_zone = zone.clone();
        if let Some(ref mut ctx) = g.context {
            ctx.focus_zone = zone.clone();
            if zone.is_some() {
                ctx.effective_zone = zone;
            }
        }
    }

    /// Returns whether the automatic preview/save overlay cleanup safeguard is active.
    pub fn overlay_safeguard_active(&self) -> bool {
        self.inner.lock().overlay_safeguard_active
    }

    /// Looks up a cached [`VehiclePhysicsSpec`] by lowercase `class_name`.
    pub fn get_cached_vehicle_spec(&self, class_name: &str) -> Option<VehiclePhysicsSpec> {
        self.vehicle_specs
            .read()
            .get(&class_name.to_ascii_lowercase())
            .cloned()
    }

    /// Caches a dynamically queried [`VehiclePhysicsSpec`].
    pub fn cache_vehicle_spec(&self, spec: VehiclePhysicsSpec) {
        self.vehicle_specs
            .write()
            .insert(spec.class_name.to_ascii_lowercase(), spec);
    }

    /// Reads cached `(CfgMarkerColors, CfgMarkers)` modset arrays, if loaded.
    pub fn get_cached_swt_tables(&self) -> Option<SweetMarkerTables> {
        self.swt_tables.read().clone()
    }

    /// Stores live `(CfgMarkerColors, CfgMarkers)` modset arrays.
    pub fn cache_swt_tables(&self, tables: SweetMarkerTables) {
        *self.swt_tables.write() = Some(tables);
    }
}

/// Derives the high-level [`SessionMode`] from live heartbeat and [`EditorContextSnapshot`].
pub fn classify_session_mode(live: bool, ctx: Option<&EditorContextSnapshot>) -> SessionMode {
    match (live, ctx) {
        (false, None) => SessionMode::Disconnected,
        (_, Some(c)) if c.active_display_idds.contains(&46) => SessionMode::LiveMission,
        (_, Some(c))
            if c.active_display_idds.contains(&53) || c.active_display_idds.contains(&37) =>
        {
            SessionMode::Briefing
        }
        (_, Some(c))
            if c.active_display_idds.contains(&132)
                || c.active_display_idds.contains(&70)
                || c.active_display_idds.contains(&52) =>
        {
            SessionMode::MpLobby
        }
        (_, Some(c)) if c.is_preview => SessionMode::MissionPreview,
        (_, Some(c)) if c.is_3den => SessionMode::EdenEditor,
        (true, _) => SessionMode::MainMenu,
        (false, Some(_)) => SessionMode::Disconnected,
    }
}
