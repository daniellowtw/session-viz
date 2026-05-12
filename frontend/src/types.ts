// Session summary for the list view
export interface SessionSummary {
  id: string
  filename: string
  created_at: string
  title: string
  message_count: number
  model: string | null
  agent: string | null
  has_thinking: boolean
  total_cost: number | null
}

// Full session detail
export interface SessionDetail {
  id: string
  created_at: string
  events: SessionEvent[]
}

// Raw event from JSONL
export interface SessionEvent {
  type: 'session' | 'message' | 'custom' | 'model_change' | 'thinking_level_change' | string
  id: string
  parentId: string | null
  timestamp: string
  // session fields
  version?: number
  cwd?: string
  // model_change fields
  modelId?: string
  provider?: string
  // thinking_level_change
  thinkingLevel?: string
  // custom fields
  customType?: string
  data?: Record<string, unknown>
  // message fields
  message?: MessagePayload
}

export interface MessagePayload {
  role: 'user' | 'assistant' | 'toolResult'
  content: ContentBlock[]
  timestamp?: number
  usage?: {
    cost?: {
      total?: number
    }
    input_tokens?: number
    output_tokens?: number
  }
}

export type ContentBlock =
  | TextBlock
  | ThinkingBlock
  | ToolCallBlock
  | ToolResultBlock

export interface TextBlock {
  type: 'text'
  text: string
}

export interface ThinkingBlock {
  type: 'thinking'
  thinking: string
}

export interface ToolCallBlock {
  type: 'toolCall'
  id: string
  name: string
  input: Record<string, unknown>
}

export interface ToolResultBlock {
  type: 'toolResult'
  toolCallId?: string
  content?: ContentBlock[]
}
