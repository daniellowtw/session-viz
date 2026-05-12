// A top-level project (one directory under ~/.claude/projects)
export interface Project {
  id: string; // raw dir name (e.g. "-home-user-co-foo")
  name: string; // decoded path (e.g. "/home/user/co/foo")
  session_count: number;
  last_active: string | null;
}

// Session summary for the list view
export interface SessionSummary {
  id: string;
  filename: string;
  created_at: string;
  title: string;
  message_count: number;
  model: string | null;
  agent: string | null;
  has_thinking: boolean;
  total_cost: number | null;
}

// Full session detail
export interface SessionDetail {
  id: string;
  created_at: string;
  cwd: string | null;
  events: SessionEvent[];
}

// Raw (normalized) event from JSONL
export interface SessionEvent {
  type:
    | "session"
    | "message"
    | "custom"
    | "model_change"
    | "thinking_level_change"
    | string;
  id: string;
  parentId?: string | null;
  timestamp: string;
  version?: number;
  cwd?: string;
  modelId?: string;
  provider?: string;
  thinkingLevel?: string;
  customType?: string;
  data?: Record<string, unknown>;
  message?: MessagePayload;
}

export interface MessagePayload {
  role: "user" | "assistant" | "toolResult";
  content: ContentBlock[];
  timestamp?: number;
  model?: string;
  usage?: {
    cost?: {
      total?: number;
    };
    input_tokens?: number;
    output_tokens?: number;
  };
}

export type ContentBlock =
  | TextBlock
  | ThinkingBlock
  | ToolCallBlock
  | ToolResultBlock;

export interface TextBlock {
  type: "text";
  text: string;
}

export interface ThinkingBlock {
  type: "thinking";
  thinking: string;
}

export interface ToolCallBlock {
  type: "toolCall";
  id: string;
  name: string;
  input: Record<string, unknown>;
}

export interface ToolResultBlock {
  type: "toolResult";
  toolCallId?: string;
  text?: string;
  content?: ContentBlock[];
}

// One hit from /api/search
export interface SearchHit {
  project_id: string;
  project_name: string;
  session_id: string;
  session_title: string;
  event_id: string;
  timestamp: string;
  role: string;
  snippet: string;
}
