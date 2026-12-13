//! The desk's own model fallback for one chat (model-fallback T1, S1-S3).
//!
//! gentle-pi ships the policy and walks the chain of the profile its SESSION
//! resolves; a desk chat is a separate RPC child whose session profile the desk
//! can neither see nor set, so the switch is made on this side, where the child's
//! pipe and the `/gentle:desktop` channel into it already are.
//!
//! One [`FallbackWatch`] belongs to one child and observes the very events the
//! app's stream carries (the forwarder offers them to it, exactly as it offers
//! the desktop hub its frames):
//!
//! - an assistant turn that ended on a provider error is remembered, with the
//!   model it came from and gentle-pi's closed category of the cause;
//! - when that run SETTLES - after Pi's own retries - a cause another model could
//!   survive starts one walk of the chain: the profile in force, its
//!   `orchestrator` chain (or the profile-wide `*` one), the first step this
//!   episode has not tried, `set_model` in place, the step's effort when it names
//!   one, and a prompt that continues the task on that model;
//! - a turn that works ends the episode, so a chain is walked once per episode;
//! - a chat whose model has no chain, a chain that is exhausted, a cause a
//!   request problem explains, and a child that answers nothing at all all leave
//!   the screen exactly as it is today: the error row stays and nothing is said.
//!
//! The sentence the user reads is the app's, built from the `set_model` reply
//! that this walk causes (`crates/app`: the fallback notice). Nothing here writes
//! a notice, fabricates an event or claims the child said something.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use gentle_core::chat::{
    chain_for, continue_prompt, effective_profile, failure_of, falls_back, next_step, split_model,
    Failure, CHAT_AGENT,
};
use gentle_core::rpc::config_store::{
    read_config, FallbackStep, FallbacksDocument, GetConfigOutcome, PinsValue, ProfilesDocument,
    StoreId, StoreValue,
};
use gentle_core::rpc::{DesktopClient, RpcCommand, RpcEvent};
use serde_json::Value;

use super::child::Writer;
use super::desktop::HostDesktopChannel;

/// What one watch reads a chat's stores through.
///
/// A seam of its own because the walk is a decision over three documents: a test
/// answers them without a process, and the real reader is the chat's own
/// `/gentle:desktop` channel ([`DesktopStores`]).
pub trait StoreReader: Send + Sync {
    /// One `get_config` answer for `store`, from this chat's own child.
    fn read(&self, store: StoreId) -> GetConfigOutcome;
}

/// The real reader: the three stores over one chat's one client, so the requests
/// number from that chat's own sequence and the child's contract is asked once.
pub struct DesktopStores {
    client: Mutex<DesktopClient<HostDesktopChannel>>,
}

impl DesktopStores {
    pub fn new(channel: HostDesktopChannel) -> Self {
        Self {
            client: Mutex::new(DesktopClient::new(channel)),
        }
    }
}

impl StoreReader for DesktopStores {
    fn read(&self, store: StoreId) -> GetConfigOutcome {
        let mut client = lock(&self.client);
        read_config(&mut client, store)
    }
}

/// How long the walk waits for the child to say which model it is on.
const PROBE_WAIT: Duration = Duration::from_secs(2);

/// How often it looks while it waits.
const PROBE_STEP: Duration = Duration::from_millis(10);

/// Which model the child is on, as the walk asks it before moving anything.
///
/// A seam of its own, and not a nicety: gentle-pi's own orchestrator walker is
/// armed in the same child, and when it already moved the run the desk must not
/// move it again - two switches would cost two steps of the chain and two
/// resumed runs. The walk trusts this answer and nothing else: `None` - a child
/// that did not answer in time - is a child the desk leaves alone.
pub trait ModelProbe: Send + Sync {
    /// The model the child's own `get_state` reports, `provider/model`, or
    /// `None` when it does not answer in time.
    fn current(&self) -> Option<String>;
}

/// The reports the child gave about the model it is on: filled by the events of
/// that child, read by [`ReportedModel`].
#[derive(Default)]
pub struct Reported {
    state: Mutex<Report>,
}

#[derive(Default)]
struct Report {
    /// The last model the child reported, `provider/model`.
    model: Option<String>,
    /// How many reports arrived, so a wait can tell a fresh one from the one it
    /// already had.
    reports: u64,
}

impl Reported {
    /// Keeps one model the child reported.
    fn note(&self, model: Option<String>) {
        let mut report = lock(&self.state);
        if model.is_some() {
            report.model = model;
        }
        report.reports += 1;
    }

    /// The model of the first report newer than `reports`, or `None` while none
    /// arrived.
    fn after(&self, reports: u64) -> Option<Option<String>> {
        let report = lock(&self.state);
        (report.reports > reports).then(|| report.model.clone())
    }

    /// How many reports arrived so far.
    fn count(&self) -> u64 {
        lock(&self.state).reports
    }
}

/// The real probe: one `get_state` to the child, and the answer the child's own
/// events carry.
pub struct ReportedModel {
    reported: Arc<Reported>,
    writer: Arc<dyn Writer>,
}

impl ReportedModel {
    pub fn new(reported: Arc<Reported>, writer: Arc<dyn Writer>) -> Self {
        Self { reported, writer }
    }
}

impl ModelProbe for ReportedModel {
    fn current(&self) -> Option<String> {
        let before = self.reported.count();
        if self.writer.send(&RpcCommand::GetState).is_err() {
            return None;
        }
        let deadline = Instant::now() + PROBE_WAIT;
        loop {
            if let Some(model) = self.reported.after(before) {
                return model;
            }
            if Instant::now() >= deadline {
                return None;
            }
            std::thread::sleep(PROBE_STEP);
        }
    }
}

/// What one chat's failures have come to so far.
#[derive(Default)]
struct Watch {
    /// The failure of the last attempt that failed, cleared by the walk it fed
    /// and by a turn that works.
    failed: Option<Failure>,
    /// The models this episode has tried, the model that failed included.
    tried: BTreeSet<String>,
    /// A walk is running: one walk of a chain at a time, per chat.
    running: bool,
}

/// One chat's fallback watch: the failure it remembers, the episode it walks and
/// the writes it makes to that chat's own child.
pub struct FallbackWatch {
    stores: Arc<dyn StoreReader>,
    writer: Arc<dyn Writer>,
    probe: Arc<dyn ModelProbe>,
    /// The reports this watch fills from the child's own events, when it owns
    /// the [`ReportedModel`] the probe asks through.
    reported: Option<Arc<Reported>>,
    state: Mutex<Watch>,
}

impl FallbackWatch {
    /// A watch with the model probe the walk asks before it moves anything.
    pub fn new(
        stores: Arc<dyn StoreReader>,
        writer: Arc<dyn Writer>,
        probe: Arc<dyn ModelProbe>,
        reported: Option<Arc<Reported>>,
    ) -> Self {
        Self {
            stores,
            writer,
            probe,
            reported,
            state: Mutex::new(Watch::default()),
        }
    }

    /// The watch of one chat's child: the stores and the model it reports over
    /// its own `/gentle:desktop` channel and its own writer.
    pub fn over_child(stores: Arc<dyn StoreReader>, writer: Arc<dyn Writer>) -> Self {
        let reported = Arc::new(Reported::default());
        let probe = Arc::new(ReportedModel::new(
            Arc::clone(&reported),
            Arc::clone(&writer),
        ));
        Self::new(stores, writer, probe, Some(reported))
    }

    /// Folds one event of this chat's child, and starts the walk a settled
    /// failure asks for on a thread of its own: the walk writes to the child and
    /// reads its stores, so the app's stream never waits for it.
    pub fn observe(self: &Arc<Self>, event: &RpcEvent) {
        match event {
            RpcEvent::MessageEnd(message) => {
                if message.role != "assistant" {
                    return;
                }
                let mut state = lock(&self.state);
                match failure_of(&message.raw) {
                    Some(failure) => state.failed = Some(failure),
                    None => {
                        // A turn that worked ends the episode: its chain is
                        // walked at most once.
                        state.failed = None;
                        state.tried.clear();
                    }
                }
            }
            RpcEvent::Response(response) => {
                // The model the child says it is on: the chip's own two
                // questions, and the one the walk asks before it moves anything.
                if let (Ok(data), "get_state" | "set_model") =
                    (&response.outcome, response.command.as_str())
                {
                    if let Some(reported) = &self.reported {
                        reported.note(model_of(data));
                    }
                }
            }
            RpcEvent::AgentSettled => {
                let start = {
                    let mut state = lock(&self.state);
                    match state.failed.take() {
                        // The walk starts on the settled run of a cause another
                        // model could survive, and on nothing else.
                        Some(failure) if falls_back(failure.category) && !state.running => {
                            state.running = true;
                            Some(failure)
                        }
                        _ => None,
                    }
                };
                if let Some(failure) = start {
                    let watch = Arc::clone(self);
                    let _ = std::thread::Builder::new()
                        .name("chat-model-fallback".to_owned())
                        .spawn(move || watch.walk(&failure));
                }
            }
            _ => {}
        }
    }

    /// One walk of the chain, and the three writes that move the chat onto its
    /// next model.
    ///
    /// Every degradation is silent - a store that did not answer, no chain, an
    /// exhausted one, a model in no valid `provider/id` shape, a child that takes
    /// no more commands - because today's behaviour is exactly that: nothing
    /// happens and the error row stays.
    fn walk(&self, failure: &Failure) {
        // The probe FAILS CLOSED: the walk moves the chat only when the child
        // itself says it is still on the model that failed. A child that cannot
        // be probed is left alone (a silent child says nothing about what its
        // own walker did), and one that reports another model was already moved
        // by gentle-pi's walker - two switches would cost two steps and two
        // resumed runs.
        let probed = self.probe.current();
        if probed.as_deref() != Some(failure.from.as_str()) {
            lock(&self.state).running = false;
            return;
        }
        if let Some(step) = self.step(failure) {
            self.move_to(failure, &step);
        }
        lock(&self.state).running = false;
    }

    /// The step this episode moves to, remembered as tried before the walk
    /// returns so the next failure of the same episode cannot pick it again.
    fn step(&self, failure: &Failure) -> Option<FallbackStep> {
        let profiles = self.profiles()?;
        let pins = self.pins()?;
        let fallbacks = self.fallbacks()?;
        let profile = effective_profile(&profiles, &pins);
        let chain = chain_for(&fallbacks, profile, CHAT_AGENT);
        let mut state = lock(&self.state);
        state.tried.insert(failure.from.clone());
        // The failed model is part of what this episode has tried, exactly as
        // gentle-pi's own walker marks it before asking for the next one.
        let picked = {
            let tried: &BTreeSet<String> = &state.tried;
            next_step(chain, Some(failure.from.as_str()), tried).cloned()
        }?;
        state.tried.insert(picked.model.clone());
        Some(picked)
    }

    /// `set_model` in place on the live child, the step's effort when it names
    /// one, and the prompt that continues the task on that model.
    fn move_to(&self, failure: &Failure, step: &FallbackStep) {
        let Some((provider, id)) = split_model(&step.model) else {
            return;
        };
        let switched = self.writer.send(&RpcCommand::SetModel {
            provider: provider.to_owned(),
            model_id: id.to_owned(),
        });
        if switched.is_err() {
            // The child took no command: nothing moved, so nothing is resumed
            // and nothing will be announced.
            return;
        }
        if let Some(level) = step.thinking.as_deref() {
            let _ = self.writer.send(&RpcCommand::SetThinkingLevel {
                level: level.to_owned(),
            });
        }
        let _ = self
            .writer
            .send(&RpcCommand::prompt(continue_prompt(failure, &step.model)));
    }

    fn profiles(&self) -> Option<ProfilesDocument> {
        match self.stores.read(StoreId::Profiles) {
            GetConfigOutcome::Read(projection) => match projection.value {
                Some(StoreValue::Profiles(document)) => Some(document),
                _ => None,
            },
            _ => None,
        }
    }

    fn pins(&self) -> Option<PinsValue> {
        match self.stores.read(StoreId::Pins) {
            GetConfigOutcome::Read(projection) => match projection.value {
                Some(StoreValue::Pins(pins)) => Some(pins),
                _ => None,
            },
            _ => None,
        }
    }

    fn fallbacks(&self) -> Option<FallbacksDocument> {
        match self.stores.read(StoreId::ProfileFallbacks) {
            GetConfigOutcome::Read(projection) => match projection.value {
                Some(StoreValue::Fallbacks(document)) => Some(document),
                _ => None,
            },
            _ => None,
        }
    }
}

/// `provider/model` of one `get_state` / `set_model` answer, the shape a chain
/// step holds.
fn model_of(data: &Value) -> Option<String> {
    let model = data.get("model")?;
    let provider = model.get("provider")?.as_str()?;
    let id = model.get("id")?.as_str()?;
    Some(format!("{provider}/{id}"))
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

/// Whether a walk of this chat is running right now. A test waits on it to know
/// the walk it started has come to whatever end it comes to.
#[cfg(test)]
impl FallbackWatch {
    fn is_running(&self) -> bool {
        lock(&self.state).running
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use gentle_core::chat::ErrorCategory;
    use gentle_core::rpc::config_store::{
        ConfigProjection, FallbackStep, FallbacksDocument, GetConfigOutcome, PinLayer, PinSource,
        PinsValue, ProfilesDocument, StoreId, StoreScope, StoreValue,
    };
    use gentle_core::rpc::{
        LayerStatus, NoAnswer, RpcCommand, RpcEvent, RpcMessage, StoreRevision,
    };
    use serde_json::json;

    use super::{FallbackWatch, ModelProbe, Reported, ReportedModel, StoreReader};
    use crate::chat_host::child::Writer;

    /// A probe that answers the model the test says the child is on.
    struct FixedProbe(Option<&'static str>);

    impl ModelProbe for FixedProbe {
        fn current(&self) -> Option<String> {
            self.0.map(str::to_owned)
        }
    }

    /// A probe whose answer the test sets as it goes, so a walk of several steps
    /// can be told each time which model the child is on.
    struct SettableProbe(Arc<Mutex<Option<String>>>);

    impl ModelProbe for SettableProbe {
        fn current(&self) -> Option<String> {
            self.0.lock().unwrap().clone()
        }
    }

    /// How long a test waits for a walk to come to its end.
    const WAIT: Duration = Duration::from_secs(10);

    /// A writer that keeps every command line the watch wrote, so a test reads
    /// the switch exactly as the child would.
    #[derive(Default)]
    struct Recorder {
        commands: Mutex<Vec<RpcCommand>>,
    }

    impl Recorder {
        fn commands(&self) -> Vec<RpcCommand> {
            self.commands.lock().unwrap().clone()
        }
    }

    impl Writer for Recorder {
        fn send(&self, command: &RpcCommand) -> std::io::Result<()> {
            self.commands.lock().unwrap().push(command.clone());
            Ok(())
        }
    }

    /// The three stores, as one chat's child answered them. A store this holds
    /// no document for answers the way a child that never answered does.
    #[derive(Default)]
    struct Stores {
        profiles: Option<ProfilesDocument>,
        pins: Option<PinsValue>,
        fallbacks: Option<FallbacksDocument>,
    }

    fn projection(store: StoreId, value: StoreValue) -> ConfigProjection {
        ConfigProjection {
            store,
            scope: StoreScope::Global,
            read_only: false,
            status: LayerStatus::Ok,
            revision: StoreRevision::parse("sha256:1f0c").expect("a revision"),
            value: Some(value),
            layers: Vec::new(),
            write_targets: Vec::new(),
        }
    }

    impl StoreReader for Stores {
        fn read(&self, store: StoreId) -> GetConfigOutcome {
            let value = match store {
                StoreId::Profiles => self.profiles.clone().map(StoreValue::Profiles),
                StoreId::Pins => self.pins.clone().map(StoreValue::Pins),
                StoreId::ProfileFallbacks => self.fallbacks.clone().map(StoreValue::Fallbacks),
                _ => None,
            };
            match value {
                Some(value) => GetConfigOutcome::Read(projection(store, value)),
                None => GetConfigOutcome::NoAnswer(NoAnswer::NotConnected),
            }
        }
    }

    fn chain_steps(models: &[(&str, Option<&str>)]) -> Vec<FallbackStep> {
        models
            .iter()
            .map(|(model, thinking)| FallbackStep {
                model: (*model).to_owned(),
                thinking: thinking.map(str::to_owned),
            })
            .collect()
    }

    /// A store holding `home`'s `orchestrator` chain, and the profile in force.
    fn stores(chain: Vec<FallbackStep>) -> Stores {
        let mut profiles = ProfilesDocument {
            active: Some("home".to_owned()),
            ..ProfilesDocument::default()
        };
        profiles
            .profiles
            .insert("home".to_owned(), Default::default());
        let mut fallbacks = FallbacksDocument::default();
        if !chain.is_empty() {
            fallbacks
                .profiles
                .entry("home".to_owned())
                .or_default()
                .insert("orchestrator".to_owned(), chain);
        }
        Stores {
            profiles: Some(profiles),
            pins: Some(PinsValue {
                resolved: true,
                winner: Some(PinLayer {
                    source: PinSource::Local,
                    profile: Some("home".to_owned()),
                }),
                ..PinsValue::default()
            }),
            fallbacks: Some(fallbacks),
        }
    }

    /// One assistant turn that ended on the provider's error, as pi sends it.
    fn failed(from: &str, message: &str) -> RpcEvent {
        let (provider, model) = from.split_once('/').expect("provider/model");
        RpcEvent::MessageEnd(RpcMessage {
            role: "assistant".to_owned(),
            raw: json!({
                "role": "assistant",
                "content": [],
                "provider": provider,
                "model": model,
                "stopReason": "error",
                "errorMessage": message,
            }),
        })
    }

    /// One assistant turn the provider answered.
    fn worked(from: &str) -> RpcEvent {
        let (provider, model) = from.split_once('/').expect("provider/model");
        RpcEvent::MessageEnd(RpcMessage {
            role: "assistant".to_owned(),
            raw: json!({
                "role": "assistant",
                "content": [{"type": "text", "text": "done"}],
                "provider": provider,
                "model": model,
                "stopReason": "stop",
            }),
        })
    }

    /// The final assistant message of a run the USER aborted: pi stamps it
    /// `stopReason: "aborted"`, never `"error"`
    /// (`pi-agent-core/dist/agent.js:376`, and gentle-pi reads it as its own
    /// outcome: `lib/agents-protocol.ts:333,351`).
    fn aborted(from: &str) -> RpcEvent {
        let (provider, model) = from.split_once('/').expect("provider/model");
        RpcEvent::MessageEnd(RpcMessage {
            role: "assistant".to_owned(),
            raw: json!({
                "role": "assistant",
                "content": [],
                "provider": provider,
                "model": model,
                "stopReason": "aborted",
            }),
        })
    }

    fn settled() -> RpcEvent {
        RpcEvent::AgentSettled
    }

    /// The watch, its recorder, and a helper that waits for the walk `observe`
    /// started to come to its end.
    fn watched(stores: Stores) -> (Arc<FallbackWatch>, Arc<Recorder>) {
        let recorder = Arc::new(Recorder::default());
        let watch = Arc::new(FallbackWatch::new(
            Arc::new(stores),
            Arc::clone(&recorder) as Arc<dyn Writer>,
            Arc::new(FixedProbe(Some("orx/main"))),
            None,
        ));
        (watch, recorder)
    }

    /// A watch over a child that reports another model than the one that failed.
    fn watched_on(stores: Stores, on: Option<&'static str>) -> (Arc<FallbackWatch>, Arc<Recorder>) {
        let recorder = Arc::new(Recorder::default());
        let watch = Arc::new(FallbackWatch::new(
            Arc::new(stores),
            Arc::clone(&recorder) as Arc<dyn Writer>,
            Arc::new(FixedProbe(on)),
            None,
        ));
        (watch, recorder)
    }

    /// A watch whose child reports the model the test names next, so a multi-step
    /// episode is told each time which model that child is on.
    fn watched_settable(
        stores: Stores,
    ) -> (
        Arc<FallbackWatch>,
        Arc<Recorder>,
        Arc<Mutex<Option<String>>>,
    ) {
        let recorder = Arc::new(Recorder::default());
        let on = Arc::new(Mutex::new(None));
        let watch = Arc::new(FallbackWatch::new(
            Arc::new(stores),
            Arc::clone(&recorder) as Arc<dyn Writer>,
            Arc::new(SettableProbe(Arc::clone(&on))),
            None,
        ));
        (watch, recorder, on)
    }

    /// Tells the settable probe which model the child is on.
    fn child_is_on(on: &Arc<Mutex<Option<String>>>, model: &str) {
        *on.lock().unwrap() = Some(model.to_owned());
    }

    /// Folds `event` and waits for any walk it started to finish.
    fn fold(watch: &Arc<FallbackWatch>, event: RpcEvent) {
        watch.observe(&event);
        let deadline = Instant::now() + WAIT;
        while watch.is_running() {
            assert!(Instant::now() < deadline, "the walk never came to its end");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn prompt_text(command: &RpcCommand) -> Option<&str> {
        match command {
            RpcCommand::Prompt { message } => Some(message),
            _ => None,
        }
    }

    #[test]
    fn a_failed_turn_moves_the_chat_to_the_next_model_and_resumes_the_task() {
        let (watch, recorder) = watched(stores(chain_steps(&[
            ("orx/main", None),
            ("orx/backup", Some("high")),
        ])));

        fold(&watch, failed("orx/main", "429 too many requests"));
        assert_eq!(
            recorder.commands(),
            Vec::new(),
            "nothing moves before the run settles"
        );

        fold(&watch, settled());
        let commands = recorder.commands();
        assert_eq!(
            commands.first(),
            Some(&RpcCommand::SetModel {
                provider: "orx".to_owned(),
                model_id: "backup".to_owned(),
            }),
            "the chat moves onto the next model of its chain"
        );
        assert_eq!(
            commands.get(1),
            Some(&RpcCommand::SetThinkingLevel {
                level: "high".to_owned(),
            }),
            "and the effort the step names"
        );
        let prompt = prompt_text(commands.get(2).expect("the task is resumed")).expect("a prompt");
        assert!(prompt.contains("orx/main"), "{prompt}");
        assert!(prompt.contains("orx/backup"), "{prompt}");
        assert_eq!(commands.len(), 3, "one switch: no further command");
    }

    #[test]
    fn a_cause_another_model_could_not_survive_says_nothing() {
        let (watch, recorder) = watched(stores(chain_steps(&[("orx/backup", None)])));
        fold(
            &watch,
            failed(
                "orx/main",
                "context length exceeded: maximum context is 200000",
            ),
        );
        fold(&watch, settled());
        assert_eq!(
            recorder.commands(),
            Vec::new(),
            "a request problem would fail on every model"
        );
    }

    /// PRESERVE (S3): a profile with no chain, and a child that answers no store
    /// at all, both leave the screen exactly as it is today.
    #[test]
    fn a_chat_whose_profile_has_no_chain_keeps_the_error_row() {
        let (watch, recorder) = watched(stores(Vec::new()));
        fold(&watch, failed("orx/main", "429 too many requests"));
        fold(&watch, settled());
        assert_eq!(recorder.commands(), Vec::new(), "no chain, no switch");

        let (unread, quiet) = watched(Stores::default());
        fold(&unread, failed("orx/main", "429 too many requests"));
        fold(&unread, settled());
        assert_eq!(quiet.commands(), Vec::new(), "no answer, no switch");
    }

    #[test]
    fn the_chain_is_walked_once_per_episode() {
        let (watch, recorder, on) = watched_settable(stores(chain_steps(&[
            ("orx/main", None),
            ("orx/backup", None),
            ("orx/last", None),
        ])));

        child_is_on(&on, "orx/main");
        fold(&watch, failed("orx/main", "429 too many requests"));
        fold(&watch, settled());
        child_is_on(&on, "orx/backup");
        fold(&watch, failed("orx/backup", "429 too many requests"));
        fold(&watch, settled());
        child_is_on(&on, "orx/last");
        fold(&watch, failed("orx/last", "429 too many requests"));
        fold(&watch, settled());

        let models: Vec<String> = recorder
            .commands()
            .iter()
            .filter_map(|command| match command {
                RpcCommand::SetModel { provider, model_id } => {
                    Some(format!("{provider}/{model_id}"))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            models,
            vec!["orx/backup".to_owned(), "orx/last".to_owned()],
            "each step is taken once, and an exhausted chain moves nowhere"
        );
    }

    #[test]
    fn a_turn_that_works_starts_a_fresh_episode() {
        let (watch, recorder, on) = watched_settable(stores(chain_steps(&[
            ("orx/main", None),
            ("orx/backup", None),
        ])));

        child_is_on(&on, "orx/main");
        fold(&watch, failed("orx/main", "429 too many requests"));
        fold(&watch, settled());
        fold(&watch, worked("orx/backup"));
        child_is_on(&on, "orx/backup");
        fold(&watch, failed("orx/backup", "429 too many requests"));
        fold(&watch, settled());

        let models: Vec<String> = recorder
            .commands()
            .iter()
            .filter_map(|command| match command {
                RpcCommand::SetModel { provider, model_id } => {
                    Some(format!("{provider}/{model_id}"))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            models,
            vec!["orx/backup".to_owned(), "orx/main".to_owned()],
            "a turn that worked ends the episode, so the chain may be walked again"
        );
    }

    /// The cause the last attempt named is the one that decides: a run whose last
    /// attempt worked never moves, even after an earlier failed attempt.
    #[test]
    fn only_the_last_attempt_of_a_run_decides() {
        let (watch, recorder) = watched(stores(chain_steps(&[("orx/backup", None)])));
        fold(&watch, failed("orx/main", "429 too many requests"));
        fold(&watch, worked("orx/main"));
        fold(&watch, settled());
        assert_eq!(
            recorder.commands(),
            Vec::new(),
            "a run that ended on a working attempt moves nothing"
        );
    }

    /// The notice is the app's, not the watch's: nothing here writes a notice or
    /// a line of the child's own stream. The only proof is the commands it wrote,
    /// which are the switch and the resume.
    #[test]
    fn the_watch_writes_the_switch_and_nothing_else() {
        let (watch, recorder) = watched(stores(chain_steps(&[("orx/backup", None)])));
        fold(&watch, failed("orx/main", "429 too many requests"));
        fold(&watch, settled());
        let written: Vec<&str> = recorder
            .commands()
            .iter()
            .map(|command| match command {
                RpcCommand::SetModel { .. } => "set_model",
                RpcCommand::SetThinkingLevel { .. } => "set_thinking_level",
                RpcCommand::Prompt { .. } => "prompt",
                RpcCommand::Abort => "abort",
                RpcCommand::NewSession => "new_session",
                RpcCommand::SwitchSession { .. } => "switch_session",
                RpcCommand::GetState => "get_state",
                RpcCommand::GetMessages { .. } => "get_messages",
                RpcCommand::GetAvailableModels => "get_available_models",
                RpcCommand::GetAvailableThinkingLevels => "get_available_thinking_levels",
                RpcCommand::GetSessionStats => "get_session_stats",
                RpcCommand::UiResponse { .. } => "ui_response",
                RpcCommand::PromptWithImages { .. } => "prompt",
            })
            .collect();
        assert_eq!(
            written,
            vec!["set_model", "prompt"],
            "the switch and the resume, and nothing a notice would need"
        );
    }

    /// A chain step in no `provider/id` shape is no model this desk can select.
    #[test]
    fn a_step_that_names_no_model_moves_nothing() {
        let (watch, recorder) = watched(stores(chain_steps(&[("no-a-model", None)])));
        fold(&watch, failed("orx/main", "429 too many requests"));
        fold(&watch, settled());
        assert_eq!(recorder.commands(), Vec::new(), "nothing selectable");
    }

    #[test]
    fn the_failed_model_is_read_from_the_turn_itself() {
        let (watch, recorder) = watched_on(
            stores(chain_steps(&[("orx/main", None), ("orx/backup", None)])),
            Some("default"),
        );
        // The turn names no provider or model at all: the chain is walked as if
        // the failing model were `default`, which no step of it is.
        let anonymous = RpcEvent::MessageEnd(RpcMessage {
            role: "assistant".to_owned(),
            raw: json!({
                "role": "assistant",
                "content": [],
                "stopReason": "error",
                "errorMessage": "429 too many requests",
            }),
        });
        fold(&watch, anonymous);
        fold(&watch, settled());
        assert_eq!(
            recorder.commands().first(),
            Some(&RpcCommand::SetModel {
                provider: "orx".to_owned(),
                model_id: "main".to_owned(),
            }),
            "the first step of the chain is the one to take"
        );
        let _ = ErrorCategory::Quota;
    }

    /// The guard that keeps one run from being moved twice: a child that already
    /// reports another model is one gentle-pi's own walker moved, and the desk
    /// adds no second switch and no second resume.
    #[test]
    fn a_child_that_already_moved_is_not_moved_again() {
        let (watch, recorder) = watched_on(
            stores(chain_steps(&[("orx/main", None), ("orx/backup", None)])),
            Some("orx/backup"),
        );
        fold(&watch, failed("orx/main", "429 too many requests"));
        fold(&watch, settled());
        assert_eq!(
            recorder.commands(),
            Vec::new(),
            "the run is on another model already"
        );
    }

    /// The real probe asks the child and reads the answer its own events carry,
    /// and it never invents a model: no answer in time is `None`.
    #[test]
    fn the_real_probe_reads_the_answer_the_child_reports() {
        let recorder = Arc::new(Recorder::default());
        let reported = Arc::new(Reported::default());
        let probe = ReportedModel::new(
            Arc::clone(&reported),
            Arc::clone(&recorder) as Arc<dyn Writer>,
        );
        let reported_after_a_moment = {
            let reported = Arc::clone(&reported);
            move || {
                let reported = Arc::clone(&reported);
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(20));
                    reported.note(Some("orx/backup".to_owned()));
                })
            }
        };

        reported_after_a_moment();
        assert_eq!(
            probe.current(),
            Some("orx/backup".to_owned()),
            "the model the child reported"
        );
        assert_eq!(
            recorder.commands(),
            vec![RpcCommand::GetState],
            "one question to the child"
        );

        let silent =
            ReportedModel::new(Arc::new(Reported::default()), Arc::new(Recorder::default()));
        assert_eq!(silent.current(), None, "no answer, no model");
    }

    /// The probe FAILS CLOSED: a child that does not say which model it is on is
    /// never switched by the desk. Nothing is moved, nothing is resumed and
    /// nothing is announced, so a child that cannot answer is left exactly as it
    /// is today.
    #[test]
    fn a_child_that_cannot_be_probed_is_never_switched() {
        let (watch, recorder) = watched_on(
            stores(chain_steps(&[("orx/main", None), ("orx/backup", None)])),
            None,
        );
        fold(&watch, failed("orx/main", "429 too many requests"));
        fold(&watch, settled());
        assert_eq!(
            recorder.commands(),
            Vec::new(),
            "an unprobeable child is not auto-switched"
        );
    }

    /// A run the user aborted moves nothing, even when an earlier attempt of it
    /// failed: pi's final message of an aborted run is `stopReason: "aborted"`
    /// (`pi-agent-core/dist/agent.js:376`), which no category classifies
    /// (`crates/gentle-core/src/chat/reducer.rs:518`), so the failure of the
    /// earlier attempt is not the one that decides.
    #[test]
    fn an_aborted_run_after_a_failed_attempt_moves_nothing() {
        let (watch, recorder) = watched(stores(chain_steps(&[("orx/backup", None)])));
        fold(&watch, failed("orx/main", "429 too many requests"));
        fold(&watch, aborted("orx/main"));
        fold(&watch, settled());
        assert_eq!(
            recorder.commands(),
            Vec::new(),
            "the user stopped the run: it is never resumed on another model"
        );
    }

    /// A `get_state` answer that arrived BEFORE the walk's question must not
    /// satisfy the probe: an old report is not the child's answer to what the
    /// walk just asked.
    #[test]
    fn a_report_from_before_the_question_is_not_an_answer() {
        let recorder = Arc::new(Recorder::default());
        let reported = Arc::new(Reported::default());
        // An earlier `get_state` (the chip's own, on the chat's open) already
        // reported the model: the walk must not take it for an answer.
        reported.note(Some("orx/main".to_owned()));
        let probe = ReportedModel::new(
            Arc::clone(&reported),
            Arc::clone(&recorder) as Arc<dyn Writer>,
        );

        assert_eq!(
            probe.current(),
            None,
            "the report that came before the question answers nothing"
        );
        assert_eq!(
            recorder.commands(),
            vec![RpcCommand::GetState],
            "the walk still asked"
        );
    }

    /// The verifier's durable pin: one failure starts one walk, however many
    /// times the child settles afterwards.
    #[test]
    fn a_second_settle_of_the_same_failure_starts_no_second_walk() {
        let (watch, recorder) = watched(stores(chain_steps(&[
            ("orx/main", None),
            ("orx/backup", None),
        ])));
        fold(&watch, failed("orx/main", "429 too many requests"));
        fold(&watch, settled());
        fold(&watch, settled());

        let switched = recorder
            .commands()
            .iter()
            .filter(|command| matches!(command, RpcCommand::SetModel { .. }))
            .count();
        let resumed = recorder
            .commands()
            .iter()
            .filter(|command| matches!(command, RpcCommand::Prompt { .. }))
            .count();
        assert_eq!(switched, 1, "exactly one switch");
        assert_eq!(resumed, 1, "exactly one resume");
        assert_eq!(recorder.commands().len(), 2, "and nothing else");
    }
}
