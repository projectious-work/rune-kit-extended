//! Shows a table of an HTTP service as a remote table (`host-adapters`).
//!
//! [`HttpTable::read`] sends a [`BlockRequest`] as JSON and reads the rows of the answer;
//! [`HttpTable::write`] sends the changes of the user. Both wait for the service, so the host calls
//! them on a thread of its own and hands the answers to
//! [`RemoteRows`](rune_kit_extended::model::grid::RemoteRows).
//!
//! # The service
//!
//! Every request is a `POST` to one address. To read:
//!
//! ```json
//! {"version": 1, "read": {"columns": ["name", "price"], "first": 0, "count": 100,
//!   "sort": [{"column": "price", "descending": true}],
//!   "filters": [{"column": "name", "contains": "bi"}, {"column": "price", "at_least": "10.50"}],
//!   "search": ""}}
//! ```
//!
//! A filter has one of `is` (a list), `is_not` (its exact opposite, which a missing value passes
//! unless `null` is listed), `contains`, `not_contains` (its opposite, which a missing value
//! passes), `at_least`, `at_most`, `missing` and `present` (both `true`).
//! Where the user joined tests by and and or, `condition` holds them besides the filters:
//! `{"any": [{"column": "name", "contains": "bi"}, {"all": […]}]}`. A service that does not know a
//! part of a request has to refuse it instead of answering with other rows.
//!
//! The answer has the values in the order of `columns`; `total` counts the rows that pass the filters
//! and can be left out:
//!
//! ```json
//! {"rows": [{"id": "7", "values": ["Birnen", "10.50"]}], "total": 1}
//! ```
//!
//! To write; the service takes all changes or none, and answers 409 if a cell no longer has the value
//! `before`:
//!
//! ```json
//! {"version": 1, "write": [{"row": "7", "column": "price", "before": "10.50", "after": "11.00"}]}
//! ```
//!
//! [`Kind`] says how each value is written. A missing value is `null`.
//!
//! # Connection and credentials
//!
//! The host brings the [`ureq::Agent`]. It decides about TLS (a feature of `ureq` that the host
//! switches on), certificates, proxies and redirects, and adds credentials in a middleware, so that
//! this package never sees them:
//!
//! ```
//! use rune_kit_extended::model::base::Id;
//! use rune_kit_extended_adapter_http::{HttpTable, Kind, ureq};
//! use ureq::{Body, SendBody, http, middleware::MiddlewareNext};
//!
//! let token = String::from("from the key store of the host");
//! let agent = ureq::Agent::config_builder()
//!     .https_only(true)
//!     .middleware(move |mut request: http::Request<SendBody>, next: MiddlewareNext| {
//!         if let Ok(value) = format!("Bearer {token}").parse() {
//!             request.headers_mut().insert("authorization", value);
//!         }
//!         next.handle(request)
//!     })
//!     .build()
//!     .new_agent();
//! let orders = HttpTable::new(agent, "https://example.com/orders")
//!     .column(Id::new("name"), Kind::Text)
//!     .column(Id::new("price"), Kind::Decimal);
//! assert_eq!(orders.columns().len(), 2);
//! ```
#![forbid(unsafe_code)]

mod error;
mod protocol;
mod value;

use std::fmt;
use std::time::Duration;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{Block, BlockRequest, CellChange};

pub use error::HttpError;
pub use ureq;
pub use value::Kind;

/// The time that a request may take if the agent of the host names none.
pub const TIMEOUT: Duration = Duration::from_secs(30);
/// The bytes that an answer may have if the host names no other number.
pub const MOST_BYTES: u64 = 4 * 1024 * 1024;
/// The most values of all filters of a request, and the most changes of an edit.
pub const MOST_VALUES: usize = 10_000;

/// A table of a service: an agent of the host, an address and the columns.
pub struct HttpTable {
    agent: ureq::Agent,
    address: String,
    columns: Vec<(Id, Kind)>,
    most_bytes: u64,
}

/// Does not name the address, which can hold a key.
impl fmt::Debug for HttpTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpTable").finish_non_exhaustive()
    }
}

impl HttpTable {
    /// The table at `address`, without columns yet. Neither may come from a user.
    pub fn new(agent: ureq::Agent, address: impl Into<String>) -> HttpTable {
        HttpTable {
            agent,
            address: address.into(),
            columns: Vec::new(),
            most_bytes: MOST_BYTES,
        }
    }

    /// Adds a column. The service gets its identity as its name.
    #[must_use]
    pub fn column(mut self, id: Id, kind: Kind) -> HttpTable {
        self.columns.push((id, kind));
        self
    }

    /// Takes answers of up to `bytes` bytes instead of [`MOST_BYTES`].
    #[must_use]
    pub fn most_bytes(mut self, bytes: u64) -> HttpTable {
        self.most_bytes = bytes;
        self
    }

    /// The identities of the columns, in the order of the values.
    pub fn columns(&self) -> Vec<Id> {
        self.columns.iter().map(|(id, _)| id.clone()).collect()
    }

    /// Reads the rows of a request.
    pub fn read(&self, request: &BlockRequest) -> Result<Block, HttpError> {
        let body = protocol::read(&self.columns, request)?;
        let answer = self.send(&body)?;
        protocol::block(&self.columns, &answer, request.count)
    }

    /// Asks the service to take all changes or none.
    pub fn write(&self, changes: &[CellChange]) -> Result<(), HttpError> {
        let body = protocol::write(&self.columns, changes)?;
        self.send(&body).map(|_| ())
    }

    fn send(&self, body: &str) -> Result<Vec<u8>, HttpError> {
        let global = self.agent.config().timeouts().global;
        let request = self
            .agent
            .post(&self.address)
            .config()
            .timeout_global(global.or(Some(TIMEOUT)))
            .http_status_as_error(false)
            .build()
            .header("accept", "application/json")
            .content_type("application/json");
        let mut answer = request.send(body)?;
        let status = answer.status();
        if !status.is_success() {
            return Err(match status.as_u16() {
                401 | 403 => HttpError::Denied,
                409 => HttpError::Conflict,
                status => HttpError::Status { status },
            });
        }
        let body = answer.body_mut().with_config().limit(self.most_bytes);
        Ok(body.read_to_vec()?)
    }
}
