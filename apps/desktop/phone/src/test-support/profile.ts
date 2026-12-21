// The phone's per-chat profile fixtures (pwa-parity S11, T13c): the shape
// PhoneChatDetailView.profile carries, typed from the generated phone contract
// so a test overrides only the field it is about.
import type {
  ChatProfileAgentView_Serialize as Agent,
  ChatProfileChainView_Serialize as Chain,
  ChatProfileDefinitionView_Serialize as Definition,
  ChatProfilePinsView_Serialize as Pins,
  ChatProfilePinLayerView_Serialize as PinLayer,
  ChatProfileStepView_Serialize as Step,
  PhoneProfileView_Serialize as ProfileView,
} from '../../../src/phone/contract'

export function profileAgent(
  agent: string,
  model: string | null = null,
  thinking: string | null = null,
  tier: string | null = null,
): Agent {
  return { agent, model, thinking, tier }
}

export function profileChain(
  agent: string,
  steps: { model: string; thinking?: string | null }[],
): Chain {
  return {
    agent,
    steps: steps.map((step): Step => ({ model: step.model, thinking: step.thinking ?? null })),
  }
}

export function profileDefinition(name: string, over: Partial<Definition> = {}): Definition {
  return {
    name,
    agents: [profileAgent('orchestrator', 'anthropic/claude-sonnet-4', 'high')],
    chains: [profileChain('*', [{ model: 'anthropic/claude-haiku-4-5', thinking: 'low' }])],
    mode: 'organic',
    controlled_engineering: false,
    ...over,
  }
}

export function profilePinLayer(over: Partial<PinLayer> & { source: string }): PinLayer {
  return { status: 'ok', profile: null, mark: null, outranked: false, writable: true, ...over }
}

export function profilePins(profile: string, over: Partial<Pins> = {}): Pins {
  const winner = profilePinLayer({ source: 'repo', profile, mark: 'winner' })
  return {
    resolved: true,
    winner,
    layers: [winner, profilePinLayer({ source: 'local', status: 'missing' })],
    reason: null,
    worktree_unresolved: false,
    ...over,
  }
}

export const PROFILE_TEAM = profileDefinition('team', {
  agents: [
    profileAgent('orchestrator', 'anthropic/claude-sonnet-4', 'high'),
    profileAgent('worker', 'openai/gpt-5-codex', 'high', 'standard'),
  ],
  chains: [
    profileChain('*', [
      { model: 'anthropic/claude-haiku-4-5', thinking: 'low' },
      { model: 'openai/gpt-5-codex', thinking: 'medium' },
    ]),
  ],
  mode: 'full-delegation',
  controlled_engineering: true,
})

export const PROFILE_FAST = profileDefinition('fast', {
  agents: [profileAgent('worker', 'openai/gpt-5-mini', 'low')],
  chains: [profileChain('worker', [{ model: 'openai/gpt-5-mini', thinking: 'low' }])],
})

/** One chat's profile view as the phone snapshot carries it, bound to `fast`. */
export function phoneProfile(over: Partial<ProfileView> = {}): ProfileView {
  return {
    chat_id: 'chat-one',
    bound: 'fast',
    bound_from_session_file: true,
    bound_origin: 'session',
    default_profile: 'team',
    profiles: [PROFILE_TEAM, PROFILE_FAST],
    pins: profilePins('fast'),
    stores: { profiles: 'read', fallbacks: 'read', pins: 'read' },
    saving: false,
    save_failed: false,
    controlled_failed: false,
    applying: false,
    apply_notice: null,
    apply_answer: null,
    apply_confirmation: null,
    chain_failed: false,
    agents_failed: false,
    new_profile_failed: false,
    new_chain_failed: false,
    pin_failed: false,
    manage_notice: null,
    ...over,
  }
}
