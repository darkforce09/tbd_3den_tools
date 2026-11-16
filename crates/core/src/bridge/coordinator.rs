//! Thread-safe bidirectional SQF <-> Rust RPC coordinator, live 3DEN context store,
//! and `"Ask AI"` long-poll / webhook event stream.

use crate::bridge::http_wire::post_loopback_webhook;
use crate::callback::CallbackBridge;
use parking_lot::{Condvar, Mutex, RwLock};
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tbd_protocol::subsystems::ai_bridge::{
    AskAiEvent, BridgeCompleteRequest, BridgeConfigureRequest, BridgeStatusResponse,
    EventsWaitResponse, PendingSqfRpc, DEFAULT_BRIDGE_PORT,
};
use tbd_protocol::subsystems::editor::{EditorContextSnapshot, FocusZone};
use tbd_protocol::subsystems::mobility::VehiclePhysicsSpec;
use tbd_protocol::{ErrorCode, ProtocolError, PROTOCOL_VERSION};

/// Maximum buffered `"Ask AI"` events retained for `/events/wait` consumers.
const MAX_BUFFERED_ASK_EVENTS: usize = 64;

/// Maximum pending SQF jobs queued simultaneously.
const MAX_PENDING_JOBS: usize = 64;

struct JobWaiter {
    done: Mutex<Option<BridgeCompleteRequest>>,
    cv: Condvar,
}

struct CoordinatorInner {
    enabled: bool,
    configured_port: u16,
    bound_port: Option<u16>,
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

struct AskRing {
    seq: u64,
    events: VecDeque<AskAiEvent>,
}

/// Shared coordinator bridging external HTTP/MCP AI callers with Arma 3's main SQF thread.
pub struct BridgeCoordinator {
    callbacks: CallbackBridge,
    inner: Mutex<CoordinatorInner>,
    ask_ring: Mutex<AskRing>,
    ask_cv: Condvar,
    vehicle_specs: RwLock<HashMap<String, VehiclePhysicsSpec>>,
    swt_tables: RwLock<Option<(Vec<String>, Vec<String>)>>,
}

impl BridgeCoordinator {
    /// Creates a new [`BridgeCoordinator`] linked to `callbacks`.
    pub fn new(callbacks: CallbackBridge) -> Self {
        Self {
            callbacks,
            inner: Mutex::new(CoordinatorInner {
                enabled: true,
                configured_port: DEFAULT_BRIDGE_PORT,
                bound_port: None,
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
            ask_ring: Mutex::new(AskRing {
                seq: 0,
                events: VecDeque::new(),
            }),
            ask_cv: Condvar::new(),
            vehicle_specs: RwLock::new(HashMap::new()),
            swt_tables: RwLock::new(None),
        }
    }

    /// Updates bridge configuration (`enabled`, `port`, `webhook_url`) and returns `(enabled, port)`.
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
        g.webhook_url = req
            .webhook_url
            .as_ref()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        Ok((g.enabled, g.configured_port))
    }

    /// Records the actual TCP port bound by [`crate::bridge::LoopbackServer`].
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
        let (is_3den, is_preview, world_name, world_size_m, mission_name) =
            if let Some(ref ctx) = g.context {
                (
                    ctx.is_3den,
                    ctx.is_preview,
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
            eden_live,
            is_3den,
            is_preview,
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
                        "live 3DEN connection required for '{method}', but Arma 3 Eden Editor is not active"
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

    /// Appends an [`AskAiEvent`], assigns its monotonic sequence number, wakes `/events/wait`
    /// long-pollers, and triggers any configured local loopback webhook asynchronously.
    pub fn push_ask_event(&self, mut event: AskAiEvent) -> u64 {
        let webhook = self.inner.lock().webhook_url.clone();
        let assigned_seq = {
            let mut ring = self.ask_ring.lock();
            ring.seq += 1;
            event.seq = ring.seq;
            while ring.events.len() >= MAX_BUFFERED_ASK_EVENTS {
                ring.events.pop_front();
            }
            ring.events.push_back(event.clone());
            ring.seq
        };
        self.ask_cv.notify_all();

        if let Some(url) = webhook {
            if let Ok(payload) = serde_json::to_string(&event) {
                std::thread::spawn(move || {
                    let _ = post_loopback_webhook(&url, &payload);
                });
            }
        }

        assigned_seq
    }

    /// Blocks up to `timeout_ms` (clamped to `30_000` ms) until an [`AskAiEvent`] with
    /// `seq > after_seq` arrives.
    pub fn wait_events(&self, after_seq: u64, timeout_ms: u64) -> EventsWaitResponse {
        let capped_ms = timeout_ms.min(30_000);
        let deadline = Instant::now() + Duration::from_millis(capped_ms);
        let mut ring = self.ask_ring.lock();
        while ring.seq <= after_seq && capped_ms > 0 {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            let _ = self.ask_cv.wait_for(&mut ring, deadline - now);
        }

        let events: Vec<AskAiEvent> = ring
            .events
            .iter()
            .filter(|ev| ev.seq > after_seq)
            .cloned()
            .collect();
        EventsWaitResponse {
            seq: ring.seq,
            has_new: !events.is_empty(),
            events,
        }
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
    pub fn get_cached_swt_tables(&self) -> Option<(Vec<String>, Vec<String>)> {
        self.swt_tables.read().clone()
    }

    /// Stores live `(CfgMarkerColors, CfgMarkers)` modset arrays.
    pub fn cache_swt_tables(&self, colors: Vec<String>, markers: Vec<String>) {
        *self.swt_tables.write() = Some((colors, markers));
    }
}
