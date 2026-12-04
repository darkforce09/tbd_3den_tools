//! System handling `agents.*` direct ACP session orchestration and computer-wide session discovery.

use crate::resources::WorldResources;
use crate::systems::{parse_params, to_json_val};
use serde_json::{Value, json};
use tbd_protocol::messages::agent_sessions::{
    AgentEventsPollRequest, CancelAgentTurnRequest, ForkAgentSessionRequest,
    GetSessionTranscriptRequest, ListAgentProvidersRequest, ListAgentSessionsRequest,
    RespondElicitationRequest, RespondPermissionRequest, ResumeAgentSessionRequest,
    SendAgentPromptRequest, SetAgentConfigRequest, SetAgentModeRequest, StartAgentSessionRequest,
    StopAgentSessionRequest,
};
use tbd_protocol::{ErrorCode, ProtocolError};

/// Dispatches all 14 `agents.*` ACP host & session discovery actions.
pub fn dispatch(
    resources: &WorldResources,
    action: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    match action {
        "list_providers" => {
            let req: ListAgentProvidersRequest = parse_params("agents.list_providers", params)?;
            to_json_val(resources.agent_host.list_providers(&req))
        }
        "list_sessions" => {
            let req: ListAgentSessionsRequest = parse_params("agents.list_sessions", params)?;
            to_json_val(resources.agent_host.list_sessions(&req))
        }
        "get_session_transcript" => {
            let req: GetSessionTranscriptRequest =
                parse_params("agents.get_session_transcript", params)?;
            to_json_val(resources.agent_host.get_session_transcript(&req)?)
        }
        "start_session" => {
            let req: StartAgentSessionRequest = parse_params("agents.start_session", params)?;
            to_json_val(resources.agent_host.start_session(&req)?)
        }
        "resume_session" => {
            let req: ResumeAgentSessionRequest = parse_params("agents.resume_session", params)?;
            to_json_val(resources.agent_host.resume_session(&req)?)
        }
        "fork_session" => {
            let req: ForkAgentSessionRequest = parse_params("agents.fork_session", params)?;
            to_json_val(resources.agent_host.fork_session(&req)?)
        }
        "send_prompt" => {
            let req: SendAgentPromptRequest = parse_params("agents.send_prompt", params)?;
            let final_prompt = build_prompt_with_context(resources, &req);
            to_json_val(resources.agent_host.send_prompt(&req, final_prompt)?)
        }
        "cancel_turn" => {
            let req: CancelAgentTurnRequest = parse_params("agents.cancel_turn", params)?;
            to_json_val(resources.agent_host.cancel_turn(&req)?)
        }
        "set_mode" => {
            let req: SetAgentModeRequest = parse_params("agents.set_mode", params)?;
            resources.agent_host.set_mode(&req)?;
            Ok(json!({ "updated": true }))
        }
        "set_config" => {
            let req: SetAgentConfigRequest = parse_params("agents.set_config", params)?;
            resources.agent_host.set_config(&req)?;
            Ok(json!({ "updated": true }))
        }
        "respond_permission" => {
            let req: RespondPermissionRequest = parse_params("agents.respond_permission", params)?;
            resources.agent_host.respond_permission(&req)?;
            Ok(json!({ "accepted": true }))
        }
        "respond_elicitation" => {
            let req: RespondElicitationRequest =
                parse_params("agents.respond_elicitation", params)?;
            resources.agent_host.respond_elicitation(&req)?;
            Ok(json!({ "accepted": true }))
        }
        "stop_session" => {
            let req: StopAgentSessionRequest = parse_params("agents.stop_session", params)?;
            to_json_val(resources.agent_host.stop_session(&req)?)
        }
        "poll_events" | "wait_events" => {
            let req: AgentEventsPollRequest = parse_params("agents.poll_events", params)?;
            to_json_val(resources.agent_host.poll_events(&req))
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown agents action '{other}'"),
        )),
    }
}

fn build_prompt_with_context(resources: &WorldResources, req: &SendAgentPromptRequest) -> String {
    if !req.include_editor_context {
        return req.prompt.clone();
    }
    let Some(ctx) = resources.bridge_rpc.latest_context() else {
        return req.prompt.clone();
    };
    let summary = serde_json::to_string_pretty(&ctx).unwrap_or_default();
    format!(
        "Live Arma 3 Eden Editor Context:\n```json\n{summary}\n```\n\nUser Prompt:\n{}",
        req.prompt
    )
}
