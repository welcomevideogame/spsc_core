use std::error::Error;
use std::fmt::Debug;
use thiserror::Error;

/// Error returned when sending a value into a channel fails because the channel is closed.
///
/// `SendError<T>` wraps the value that was being sent, allowing the caller
/// to recover or retry the item if desired.
///
#[derive(Debug, Clone, Error, PartialEq)]
#[error("send failed, channel is closed")]
pub struct SendError<T>(
    /// The value that failed to be sent
    pub T,
);

impl<T> From<SendError<T>> for Box<dyn Error + Send>
where
    T: Send + Debug + 'static,
{
    /// Converts a `SendError<T>` into a boxed dynamic error (`Box<dyn Error + Send>`).
    ///
    /// This is useful when you want to treat channel send failures
    /// as a generic error type that can be propagated or stored.
    fn from(err: SendError<T>) -> Self {
        Box::new(err)
    }
}
