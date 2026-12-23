//! Pure core of the phone hub (ADR 0006, T1).
//!
//! No HTTP, no sockets, no filesystem: this crate only holds the hub's values,
//! their invariants and the decisions the hub server makes from them. Callers
//! pass the clock in (`Timestamp`, epoch seconds), so every rule here is
//! deterministic and testable without a running server.

pub mod error;
pub mod machine;
pub mod machine_id;
pub mod pairing;
pub(crate) mod random;
pub mod registry;
pub mod route;
pub mod time;
pub mod token;
pub mod url;
pub mod view;

pub use error::HubError;
pub use machine::Machine;
pub use machine_id::MachineId;
pub use pairing::{PairingCode, PairingCodes};
pub use registry::MachineRegistry;
pub use route::{resolve, ResolvedRoute};
pub use time::{Timestamp, ONLINE_WINDOW_SECS};
pub use token::PairingToken;
pub use url::TailnetUrl;
pub use view::MachineRow;
