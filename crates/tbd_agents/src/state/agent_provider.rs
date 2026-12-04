//! Supported ACP agent providers, default launch commands, and install hints.

use crate::error::{AgentError, Result};
use std::str::FromStr;

/// Canonical identifier for every supported ACP agent provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AgentProviderKey {
    /// Anthropic Claude Code ACP adapter.
    Claude,
    /// Google Antigravity (`agy acp`).
    Antigravity,
    /// Google Gemini CLI (`gemini --experimental-acp`).
    GeminiCli,
    /// OpenAI Codex ACP adapter.
    Codex,
    /// OpenCode ACP adapter.
    OpenCode,
    /// Block Goose ACP adapter.
    Goose,
    /// Alibaba Qwen Code ACP adapter.
    Qwen,
}

impl AgentProviderKey {
    /// Complete ordered list of supported ACP providers.
    pub const ALL: [Self; 7] = [
        Self::Claude,
        Self::Antigravity,
        Self::GeminiCli,
        Self::Codex,
        Self::OpenCode,
        Self::Goose,
        Self::Qwen,
    ];

    /// Stable wire/JSON key (for example `"claude"`, `"gemini_cli"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Antigravity => "antigravity",
            Self::GeminiCli => "gemini_cli",
            Self::Codex => "codex",
            Self::OpenCode => "opencode",
            Self::Goose => "goose",
            Self::Qwen => "qwen",
        }
    }

    /// Human-readable display name.
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Antigravity => "Antigravity",
            Self::GeminiCli => "Gemini CLI",
            Self::Codex => "OpenAI Codex",
            Self::OpenCode => "OpenCode",
            Self::Goose => "Goose",
            Self::Qwen => "Qwen Code",
        }
    }

    /// Default ACP adapter command line.
    pub const fn default_command(self) -> &'static str {
        match self {
            Self::Claude => "npx -y @agentclientprotocol/claude-agent-acp@0.113.0",
            Self::Antigravity => "agy acp",
            Self::GeminiCli => "gemini --experimental-acp",
            Self::Codex => "npx -y @zed-industries/codex-acp@0.16.0",
            Self::OpenCode => "npx -y opencode-ai@1.19.6 acp",
            Self::Goose => "goose acp",
            Self::Qwen => "npx -y @qwen-code/qwen-code@0.28.7 --acp",
        }
    }

    /// Actionable install guidance shown when the executable is absent from `PATH`.
    pub const fn install_hint(self) -> &'static str {
        match self {
            Self::Claude => {
                "Install Node.js/npm so `npx @agentclientprotocol/claude-agent-acp` is available."
            }
            Self::Antigravity => "Install Google Antigravity so `agy` is on PATH.",
            Self::GeminiCli => "Install `@google/gemini-cli` so `gemini` is on PATH.",
            Self::Codex => "Install Node.js/npm so `npx @zed-industries/codex-acp` is available.",
            Self::OpenCode => "Install Node.js/npm so `npx opencode-ai` is available.",
            Self::Goose => "Install Goose CLI so `goose` is on PATH.",
            Self::Qwen => "Install Node.js/npm so `npx @qwen-code/qwen-code` is available.",
        }
    }
}

impl FromStr for AgentProviderKey {
    type Err = AgentError;

    fn from_str(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "claude" | "claude_code" | "claude-code" => Ok(Self::Claude),
            "antigravity" | "agy" => Ok(Self::Antigravity),
            "gemini_cli" | "gemini-cli" | "gemini" => Ok(Self::GeminiCli),
            "codex" | "openai_codex" | "openai-codex" => Ok(Self::Codex),
            "opencode" | "open_code" | "open-code" => Ok(Self::OpenCode),
            "goose" => Ok(Self::Goose),
            "qwen" | "qwen_code" | "qwen-code" => Ok(Self::Qwen),
            _ => Err(AgentError::UnknownProvider(raw.to_string())),
        }
    }
}
