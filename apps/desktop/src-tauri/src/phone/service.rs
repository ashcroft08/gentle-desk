//! The switch's own machinery (phone-access S2, S3, T1b): the loopback server
//! that exists only while the Settings switch is on, the secret prefix it
//! compares, and what the last read of Tailscale said.
//!
//! One lock, and nothing slow under it. The server's own start and stop are the
//! only writes it holds, and both are short (a bind, then the accept threads
//! joined); a `tailscale` read NEVER runs under it, because those reads are
//! processes that may take their whole deadline. [`refresh`](Service::refresh)
//! does exactly that: it reads first, with no lock held, and stores the answer
//! afterwards.
//!
//! `OFF` is the absence of a server, not a stopped one: [`stop`](Service::stop)
//! takes the running server out and drops it, which closes both listeners and
//! joins the accept threads before it returns - so the port is free the moment
//! the switch is off, and a machine with the switch off opens no port at all
//! (S2).
//!
//! The tailnet and serve reads are the two seams of this type, so every test
//! answers for a machine without a tailnet and without a CLI:
//! [`Tailnet`](super::Tailnet) for the MagicDNS name and the owner,
//! [`ServeRead`](super::ServeRead) for what `tailscale serve` publishes.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use super::access::Access;
use super::action::Actions;
use super::attachments::{Attachments, ATTACHMENTS_DIR};
use super::composer::ComposerCatalog;
use super::hub_agent::read_agent_token;
use super::hub_client::{
    read_hub_client, HttpHubMomentTransport, HubMomentReporter, HubMomentTransport,
};
use super::hub_proxy::{FileHubDirectory, HUB_MACHINES_FILE};
use super::live::Live;
use super::prefix::{state_dir, PrefixStore};
use super::push::{
    FoldMoments, HttpTransport, MomentKind, NetworkErrorKind, PushError, PushOutcome, PushSender,
    PushStore, PushTransport,
};
use super::saved::Saved;
use super::serve::{CliServe, ServeRead, ServeStatus};
use super::server::{Config, Server};
use super::tailnet::{CliTailnet, Tailnet, TailnetFacts};
use super::workspaces::Workspaces;
use crate::contract::{
    PhoneHubMachineView, PhonePushDeviceView, PhonePushLastResultView, PhonePushNetworkView,
    PhonePushOutcomeView, PhoneTailnetView, PhoneView,
};

/// What the service tells when retention deletes stored documents, so the
/// desktop's attachment store drops pending references to them
/// (phone-attachments T5 F1).
pub type PruneSink = Arc<dyn Fn(&[PathBuf]) + Send + Sync>;

/// The last read of this machine: the tailnet facts and what Tailscale serves,
/// `None` until the first read answers.
#[derive(Debug, Clone, Default)]
struct Status {
    facts: Option<Result<TailnetFacts, String>>,
    serve: Option<Result<ServeStatus, String>>,
}

/// Everything the phone section owns, behind one lock.
#[derive(Default)]
struct Inner {
    /// The secret prefix of this run, opened the first time the switch is on.
    /// Kept across a stop, so turning the switch off and on again keeps the
    /// address the phone already has on its home screen.
    prefix: Option<Arc<PrefixStore>>,
    /// Web Push's key pair and subscription store (web-push S3, T3), opened
    /// beside the prefix the first time the server starts. It creates no key or
    /// subscription file while the `phone_push` flag is OFF.
    push: Option<Arc<PushStore>>,
    /// The running server, `None` while the switch is off.
    running: Option<Server>,
    /// What the last read answered.
    status: Status,
    /// Why the last start failed, cleared by the next one that works.
    notice: Option<String>,
}

/// The phone access service of one app run.
pub struct Service {
    /// Where the secret prefix is kept, resolved once from the environment.
    /// `None` when this machine has no roaming app data folder: then the secret
    /// cannot be stored and the switch says so instead of opening a server with
    /// a prefix nothing knows.
    dir: Option<PathBuf>,
    /// The app-owned document folder beside the prefix
    /// (`<roaming app data>/gentle-desk/phone/attachments`, S4; T3). `None` when
    /// this machine has no roaming app data folder; nothing is created until
    /// the first accepted document.
    attachments: Option<Arc<Attachments>>,
    /// Where `tailscale status --json` is read from.
    tailnet: Arc<dyn Tailnet>,
    /// Where `tailscale serve status --json` is read from.
    serve: Arc<dyn ServeRead>,
    /// The port and the bounds of the server.
    config: Config,
    /// The live hub of this run (phone-access S4): one per run, kept across a
    /// stop and a start, so the bridge feeds ONE hub whatever the switch does.
    live: Arc<Live>,
    /// What runs the actions (phone-access S6 P2, T4): one cell per run, so
    /// the bridge arms it once and every server this service starts shares it.
    actions: Arc<Actions>,
    /// What lists and reads the STORED sessions (phone-sessions S1, S2): one cell
    /// per run, armed once by the bridge, and shared by every server this service
    /// starts.
    saved: Arc<Saved>,
    /// What lists every known workspace (phone-new-chat S2, T2): one cell per
    /// run, armed once by the bridge, shared across starts and stops.
    workspaces: Arc<Workspaces>,
    /// The app's composer catalog for a new chat (pwa-parity S6).
    composer: Arc<ComposerCatalog>,
    /// Whether the `phone_push` config flag is ON (web-push S3, T3). Shared with
    /// every `Access` this service builds, so changing it applies to the running
    /// server without a restart. OFF is the default and refuses every push route.
    push_enabled: Arc<AtomicBool>,
    /// Told the paths retention deleted on start (phone-attachments T5 F1).
    prune_sink: Mutex<Option<PruneSink>>,
    /// The sender of T4 (transport + per-endpoint 429 backoff). Replaced only by
    /// [`Service::set_push_transport`] (tests); the default is [`HttpTransport`].
    /// Shared through an `Arc` with the push store's removal hook, so an
    /// unsubscribe always prunes the sender that is current at that moment.
    push_sender: Arc<Mutex<Arc<PushSender>>>,
    /// Per-chat done latch for the S2 dedupe (chat id -> already pushed for the
    /// current finished turn). Cleared when a turn starts or retries, set when
    /// the done moment fired, so AgentEnd + AgentSettled push once.
    push_done: Mutex<HashSet<String>>,
    /// The agent-to-hub reporter (phone-hub T4): the injectable transport seam
    /// and bounded timeout. Replaced only by [`Service::set_hub_moment_transport`]
    /// (tests); the default is [`HttpHubMomentTransport`].
    hub_moment_reporter: Arc<Mutex<Arc<HubMomentReporter>>>,
    inner: Mutex<Inner>,
}

impl Service {
    /// The service of this app run: the roaming app data folder
    /// (`<roaming app data>/gentle-desk/phone`, where the app config already
    /// lives) and the real CLIs.
    pub fn live() -> Self {
        let root = gentle_backend::dirs::roaming_data_root();
        Self::new(
            state_dir(root.as_deref().map(Path::as_os_str)),
            Arc::new(CliTailnet::new()),
            Arc::new(CliServe::new()),
            Config::default(),
        )
    }

    /// The phone state folder this service keeps the prefix, token and hub
    /// machines in, `None` when this machine has no settings folder.
    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    /// The same service over the pieces a test names: the folder the prefix is
    /// kept in, the two reads and the server's bounds.
    pub fn new(
        dir: Option<PathBuf>,
        tailnet: Arc<dyn Tailnet>,
        serve: Arc<dyn ServeRead>,
        config: Config,
    ) -> Self {
        let attachments = dir
            .as_ref()
            .map(|folder| Arc::new(Attachments::new(folder.join(ATTACHMENTS_DIR))));
        Self {
            attachments,
            dir,
            tailnet,
            serve,
            config,
            live: Arc::new(Live::new()),
            actions: Arc::new(Actions::new()),
            saved: Arc::new(Saved::new()),
            workspaces: Arc::new(Workspaces::new()),
            composer: Arc::new(ComposerCatalog::new()),
            push_enabled: Arc::new(AtomicBool::new(false)),
            prune_sink: Mutex::new(None),
            push_sender: Arc::new(Mutex::new(Arc::new(PushSender::new(Arc::new(
                HttpTransport::new(),
            ))))),
            push_done: Mutex::new(HashSet::new()),
            hub_moment_reporter: Arc::new(Mutex::new(Arc::new(HubMomentReporter::new(Arc::new(
                HttpHubMomentTransport::new(),
            ))))),
            inner: Mutex::new(Inner::default()),
        }
    }

    /// The live hub this run's phone server serves from (phone-access S4).
    ///
    /// The bridge arms it with what builds a topic's snapshot and signals it on
    /// every push; the server subscribes to it for each open stream. It lives as
    /// long as the run, so a server that is stopped and started again does not
    /// lose what the app feeds it.
    pub fn live_hub(&self) -> &Arc<Live> {
        &self.live
    }

    /// The cell that runs the actions (phone-access S6 P2, T4): the bridge
    /// arms it once with the handler of its own, and the server shares it across
    /// every start and stop.
    pub fn actions(&self) -> &Arc<Actions> {
        &self.actions
    }

    /// The cell that lists and reads the stored sessions (phone-sessions S1, S2):
    /// the bridge arms it once with the app's own index and session-file seam, and
    /// the server shares it across every start and stop.
    pub fn saved(&self) -> &Arc<Saved> {
        &self.saved
    }

    /// The cell that lists the known workspaces, shared by every server start.
    /// The app's composer catalog (pwa-parity S6): one cell per run.
    pub fn composer(&self) -> &Arc<ComposerCatalog> {
        &self.composer
    }

    pub fn workspaces(&self) -> &Arc<Workspaces> {
        &self.workspaces
    }

    /// The app-owned folder for phone documents (S4; T3), `None` when this
    /// machine has no phone state folder. The folder itself is created only when
    /// the first accepted document arrives.
    pub fn attachments(&self) -> Option<Arc<Attachments>> {
        self.attachments.clone()
    }

    /// Install what is told every stored document path retention deleted
    /// (phone-attachments T5 F1): the bridge drops pending references to them.
    pub fn arm_prune_sink(&self, sink: PruneSink) {
        *lock(&self.prune_sink) = Some(sink);
    }

    /// Tells the armed sink about deleted paths, if any were deleted.
    fn note_pruned(&self, paths: &[PathBuf]) {
        if paths.is_empty() {
            return;
        }
        let sink = lock(&self.prune_sink).clone();
        if let Some(sink) = sink {
            sink(paths);
        }
    }

    /// Set whether Web Push's routes are enabled (web-push S3, T3). OFF is the
    /// default; while OFF the three push routes refuse and the store writes
    /// nothing. The shared flag is read by every running server of this service.
    pub fn set_push(&self, on: bool) {
        self.push_enabled.store(on, Ordering::SeqCst);
        if on {
            // Runtime toggle ON: warm the already-opened store so the fold
            // thread never does a cold subscription read on a pending moment.
            let opened = { lock(&self.inner).push.clone() };
            if let Some(store) = opened {
                let _ = store.subscriptions();
            }
        }
    }

    /// Whether the `phone_push` flag is ON right now (web-push T4): the fold
    /// hook reads it before touching the store or spawning a send.
    pub fn push_enabled(&self) -> bool {
        self.push_enabled.load(Ordering::SeqCst)
    }

    /// Replace the transport the push sender uses (tests). The production
    /// default is [`HttpTransport`]; replacing it resets the 429 backoff map.
    pub fn set_push_transport(&self, transport: Arc<dyn PushTransport>) {
        *lock(&self.push_sender) = Arc::new(PushSender::new(transport));
    }

    /// Replace the transport the agent-to-hub moment reporter uses (phone-hub
    /// T4, tests). The production default is [`HttpHubMomentTransport`].
    pub fn set_hub_moment_transport(&self, transport: Arc<dyn HubMomentTransport>) {
        *lock(&self.hub_moment_reporter) = Arc::new(HubMomentReporter::new(transport));
    }

    /// Apply the S2 moments one fold detected (web-push T4). Runs on the
    /// folding thread and never waits for the network: the store check is a
    /// cached read, and the actual POSTs run on a worker thread.
    ///
    /// Rules kept here, in order:
    /// - the done latch is updated for every fold regardless of the flag, so
    ///   nothing is later replayed as a stale moment;
    /// - a done moment pushes once per (chat, kind) until a new turn starts;
    /// - no moment is suppressed for viewing: a backgrounded PWA can keep its
    ///   chat stream open for minutes and the server cannot see page visibility,
    ///   so the phone's service worker decides from a visible window;
    /// - nothing fires while `phone_push` is OFF or there is no subscription.
    pub(crate) fn notify_fold(&self, signals: FoldMoments) {
        let mut to_send = Vec::new();
        {
            let mut done = lock(&self.push_done);
            for chat_id in &signals.reset_done {
                done.remove(chat_id);
            }
            for moment in signals.moments {
                if moment.kind == MomentKind::Done && !done.insert(moment.chat_id.clone()) {
                    continue;
                }
                to_send.push(moment);
            }
        }
        // The agent-to-hub report of a done moment (phone-hub T4) runs even
        // while this machine's own phone push is off: it is the hub's push that
        // notifies the phone. Nothing is started when no hub client is
        // configured, so single-machine behaviour is unchanged.
        let done_titles: Vec<String> = to_send
            .iter()
            .filter(|moment| moment.kind == MomentKind::Done)
            .map(|moment| moment.title.clone())
            .collect();
        if !done_titles.is_empty() {
            self.report_done_to_hub(done_titles);
        }
        if to_send.is_empty() || !self.push_enabled() {
            return;
        }
        let Ok(store) = self.push_store() else {
            return;
        };
        match store.subscriptions() {
            Ok(subscriptions) if !subscriptions.is_empty() => {}
            _ => return,
        }
        let sender = lock(&self.push_sender).clone();
        let enabled = Arc::clone(&self.push_enabled);
        std::thread::spawn(move || {
            for moment in to_send {
                if !enabled.load(Ordering::SeqCst) {
                    continue;
                }
                // One subscription's refusal never stops the others and never
                // logs; `send_moment` handles every response rule itself.
                let _ = sender.send_moment(&store, &moment);
            }
        });
    }

    /// Report each finished reply to the configured hub on a worker thread
    /// (phone-hub T4). The config is read once; an unconfigured or invalid
    /// client starts no thread. Failures are silent and never touch a chat turn.
    fn report_done_to_hub(&self, titles: Vec<String>) {
        let Some(dir) = self.dir.as_deref() else {
            return;
        };
        let Some(client) = read_hub_client(dir) else {
            return;
        };
        let reporter = lock(&self.hub_moment_reporter).clone();
        let _ = std::thread::Builder::new()
            .name("hub-moment-report".to_owned())
            .spawn(move || {
                for title in titles {
                    let _ = reporter.report_done(&client, &title);
                }
            });
    }

    /// Send the Settings test notification (kind `done`, chat title
    /// `gentle-desk`) through the service's own sender on a worker thread, so it
    /// shares the configured transport and records its outcome in the store.
    pub(crate) fn send_test_push(&self) {
        if !self.push_enabled() {
            return;
        }
        let Ok(store) = self.push_store() else {
            return;
        };
        let sender = lock(&self.push_sender).clone();
        let enabled = Arc::clone(&self.push_enabled);
        std::thread::spawn(move || {
            if enabled.load(Ordering::SeqCst) {
                let moment = super::push::Moment {
                    kind: MomentKind::Done,
                    chat_id: "gentle-desk".to_owned(),
                    title: "gentle-desk".to_owned(),
                    workspace: None,
                    message: None,
                };
                let _ = sender.send_moment(&store, &moment);
            }
        });
    }

    /// The Web Push key/subscription store of this run, opened the first time
    /// one is asked for. Opening the store creates no key or subscription file;
    /// the files appear only when a push route runs while the flag is ON (or
    /// when the prefix is rotated).
    pub fn push_store(&self) -> Result<Arc<PushStore>, String> {
        if let Some(push) = lock(&self.inner).push.clone() {
            return Ok(push);
        }
        let dir = self.dir.as_deref().ok_or_else(no_folder)?;
        let opened = Arc::new(PushStore::open(dir)?);
        let sender = Arc::clone(&self.push_sender);
        opened.on_removed(Arc::new(move |endpoint: &str| {
            lock(&sender).forget(endpoint);
        }));
        let mut inner = lock(&self.inner);
        Ok(Arc::clone(inner.push.get_or_insert(opened)))
    }

    /// Open the loopback listeners, if they are not open already.
    ///
    /// Answers `Err` with the reason the user can read when the port is taken or
    /// the secret cannot be kept: the failure is the section's own line
    /// ([`PhoneView::notice`]), never a crashed app. A start of a server that is
    /// already running is a no-op, so the switch can be asked twice.
    pub fn start(&self) -> Result<(), String> {
        // Retention on server start (S4; T3): delete files older than 7 days,
        // without creating the folder when it does not exist.
        if let Some(store) = &self.attachments {
            if let Ok(pruned) = store.prune(std::time::SystemTime::now()) {
                self.note_pruned(&pruned);
            }
        }
        let prefix = self.prefix()?;
        let push = self.push_store()?;
        // Prewarm the subscription cache while the flag is ON: notify_fold then
        // sees an already-loaded list and never does first-touch disk I/O on
        // the folding thread when a moment is pending (web-push T4, F-2).
        if self.push_enabled() {
            let _ = push.subscriptions();
        }
        let mut inner = lock(&self.inner);
        if inner.running.is_some() {
            return Ok(());
        }
        let access = Arc::new(
            Access::with_live(
                Arc::clone(&self.live),
                Arc::clone(&self.tailnet),
                Arc::clone(&prefix),
                self.config.limits,
            )
            .with_actions(Arc::clone(&self.actions))
            .with_saved(Arc::clone(&self.saved))
            .with_workspaces(Arc::clone(&self.workspaces))
            .with_composer(Arc::clone(&self.composer))
            .with_push(push, Arc::clone(&self.push_enabled))
            .with_push_sender(Arc::clone(&self.push_sender)),
        );
        match Server::start(self.config, access) {
            Ok(server) => {
                inner.running = Some(server);
                inner.notice = None;
                Ok(())
            }
            Err(error) => {
                inner.notice = Some(error.clone());
                Err(error)
            }
        }
    }

    /// Close the listeners, if any are open. The port is free when this returns.
    pub fn stop(&self) {
        // Taken out under the lock and dropped with none held: dropping the
        // server joins its accept threads, which is not work to do under a lock.
        let running = lock(&self.inner).running.take();
        if let Some(running) = running {
            running.stop();
        }
    }

    /// Whether the server is listening right now.
    pub fn running(&self) -> bool {
        lock(&self.inner).running.is_some()
    }

    /// Give the phone a new secret, answering the fresh value. The running
    /// server compares it from its next request on, because the store is shared.
    /// Rotating also replaces the VAPID key pair and drops every subscription
    /// (web-push S3, T3): a subscription made for the old key is invalid under
    /// the new one. While `phone_push` is OFF and no push file exists, rotation
    /// leaves Web Push untouched so a disabled feature materializes nothing.
    pub fn rotate(&self) -> Result<String, String> {
        let fresh = self.prefix()?.rotate()?;
        let opened = { lock(&self.inner).push.clone() };
        let rotate_push = self.push_enabled.load(Ordering::SeqCst)
            || opened.as_ref().is_some_and(|store| store.has_files());
        if rotate_push {
            let store = match opened {
                Some(store) => store,
                None => self.push_store()?,
            };
            store.rotate().map_err(|error| match error {
                PushError::Storage(reason) => reason,
                PushError::Invalid => "the push signing key could not be replaced".to_owned(),
            })?;
        }
        Ok(fresh)
    }

    /// Read `tailscale status --json` and `tailscale serve status --json`, now,
    /// and keep what they answered.
    ///
    /// No lock is held while a CLI runs: both reads are processes with a deadline
    /// of their own, and a section asking for a re-read must never hold the
    /// server's own state for the seconds a hung `tailscaled` takes.
    pub fn refresh(&self) {
        let facts = self.tailnet.facts();
        let serve = self.serve.read();
        lock(&self.inner).status = Status {
            facts: Some(facts),
            serve: Some(serve),
        };
    }

    /// The section's whole slice (T1b): the switch as the config holds it, what
    /// the server is doing, the two copyable lines and the tailnet facts.
    pub fn view(&self, on: bool) -> PhoneView {
        let inner = lock(&self.inner);
        let prefix = inner
            .running
            .as_ref()
            .and_then(|_server| inner.prefix.as_ref())
            .map(|store| store.current());
        let port = match inner.running.as_ref() {
            Some(server) => server.port(),
            None => self.config.port,
        };
        let listening: Vec<String> = inner
            .running
            .as_ref()
            .map(|server| server.addresses().iter().map(ToString::to_string).collect())
            .unwrap_or_default();
        let tailnet = match &inner.status.facts {
            None => PhoneTailnetView::Unread,
            Some(Ok(facts)) => PhoneTailnetView::Ready {
                machine: facts.dns_name.clone(),
                owner_verified: true,
            },
            Some(Err(reason)) => PhoneTailnetView::Unavailable {
                reason: reason.clone(),
            },
        };
        // The access is published only while this server is there to answer:
        // a serve entry of a stopped server publishes nothing to open.
        let published = match (&inner.status.serve, prefix.as_deref()) {
            (Some(Ok(serve)), Some(prefix)) => serve.publishes(port, prefix),
            _ => false,
        };
        let push = self.push_enabled();
        let push_devices: Vec<PhonePushDeviceView> = if push {
            inner
                .push
                .as_ref()
                .and_then(|store| store.subscriptions().ok())
                .unwrap_or_default()
                .into_iter()
                .map(|entry| PhonePushDeviceView {
                    label: entry.label,
                    created_at: entry.created_at as f64,
                    last_push_at: entry.last_push_at.map(|at| at as f64),
                    last_result: entry.last_result.map(push_last_result_view),
                })
                .collect()
        } else {
            Vec::new()
        };
        let (command, address) = match prefix.as_deref() {
            Some(prefix) => {
                // The serve line the user runs once, and the address the phone
                // opens are two halves of the SAME mapping, and the mapping is
                // Tailscale's: that line mounts `/` on the tailnet host and
                // proxies to the target it names, so the secret path is
                // Tailscale's config and not the browser's
                // (`tailscale serve status --json` reports
                // `Handlers: {"/": {"Proxy": "http://127.0.0.1:<port>/<prefix>"}}`).
                // Tailscale prepends that path itself, which is why the address
                // the phone opens is the ROOT and never `/<prefix>/`: the root
                // arrives at this server as `/<prefix>/` (the shell), while a
                // prefixed address would arrive as `/<prefix>/<prefix>/` and be
                // a 404 - the maintainer met exactly that on the real phone.
                //
                // Nothing is weakened by that: this server still admits only
                // the tailnet owner (`Tailscale-User-Login`) and still requires
                // the prefix in the path it is asked for, so the secret keeps
                // guarding the loopback port against other programs of this
                // computer - it is simply never part of the address.
                let command = format!("tailscale serve --bg http://127.0.0.1:{port}/{prefix}");
                let address = match &tailnet {
                    PhoneTailnetView::Ready { machine, .. } => Some(format!("https://{machine}/")),
                    _ => None,
                };
                (Some(command), address)
            }
            None => (None, None),
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .unwrap_or(0);
        let hub_agent_token = self
            .dir
            .as_deref()
            .and_then(read_agent_token)
            .map(|token| token.expose().to_owned());
        let hub_machines = self
            .dir
            .as_deref()
            .map(|dir| {
                FileHubDirectory::new(dir.join(HUB_MACHINES_FILE))
                    .desktop_rows(now)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|machine| PhoneHubMachineView {
                        id: machine.id.as_str().to_owned(),
                        name: machine.name,
                        base_url: machine.base_url,
                        online: machine.online,
                        last_seen: machine.last_seen.map(|seen| seen as f64),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let hub_client = self.dir.as_deref().and_then(read_hub_client);
        let hub_client_url = hub_client.as_ref().map(|client| client.events_url.clone());
        let hub_client_connected = hub_client.is_some();
        PhoneView {
            on,
            running: inner.running.is_some(),
            port,
            prefix,
            command,
            address,
            listening,
            tailnet,
            published,
            notice: inner.notice.clone(),
            push,
            push_devices,
            hub_agent_token,
            hub_machines,
            hub_client_connected,
            hub_client_url,
        }
    }

    /// The secret store of this run, opened the first time it is asked for.
    ///
    /// Outside the lock when it opens a file, and installed under it afterwards,
    /// so a rotation and a start can never end up with two stores.
    fn prefix(&self) -> Result<Arc<PrefixStore>, String> {
        if let Some(prefix) = lock(&self.inner).prefix.clone() {
            return Ok(prefix);
        }
        let dir = self.dir.as_deref().ok_or_else(no_folder)?;
        let opened = Arc::new(PrefixStore::open(dir)?);
        let mut inner = lock(&self.inner);
        Ok(Arc::clone(inner.prefix.get_or_insert(opened)))
    }
}

impl Default for Service {
    fn default() -> Self {
        Self::live()
    }
}

/// Map one stored attempt into the closed view Settings draws; the endpoint,
/// keys and any transport text never cross.
fn push_last_result_view(attempt: super::push::PushAttempt) -> PhonePushLastResultView {
    let (outcome, status, network) = match attempt.outcome {
        PushOutcome::Ok => (PhonePushOutcomeView::Ok, None, None),
        PushOutcome::Gone { status } => (PhonePushOutcomeView::Gone, Some(status), None),
        PushOutcome::Throttled => (PhonePushOutcomeView::Throttled, None, None),
        PushOutcome::Refused { status } => (PhonePushOutcomeView::Refused, Some(status), None),
        PushOutcome::Network { kind } => {
            let kind = match kind {
                NetworkErrorKind::Timeout => PhonePushNetworkView::Timeout,
                NetworkErrorKind::Connect => PhonePushNetworkView::Connect,
                NetworkErrorKind::Other => PhonePushNetworkView::Other,
            };
            (PhonePushOutcomeView::Network, None, Some(kind))
        }
    };
    PhonePushLastResultView {
        outcome,
        status,
        network,
        at_ms: attempt.at_ms as f64,
    }
}

/// Why nothing can be served when this machine has no folder to keep the secret
/// in: S3's prefix is what makes the bridge private to this user's phone, so a
/// run that cannot store one serves none.
fn no_folder() -> String {
    "phone access needs a folder for its secret, and this computer's settings folder was not found"
        .to_owned()
}

/// A lock that survives a poisoned mutex: a thread that died must not stop the
/// switch from working.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}
