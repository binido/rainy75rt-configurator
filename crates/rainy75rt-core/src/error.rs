use thiserror::Error;

/// Low-level transport failures produced by a HID backend.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TransportError {
    #[error("permission denied opening HID device: {0}")]
    PermissionDenied(String),

    #[error("HID device disconnected: {0}")]
    Disconnected(String),

    #[error("HID transport closed")]
    Closed,

    #[error("HID I/O error: {0}")]
    Io(String),
}

/// Top-level error returned by `rainy75rt-core` operations.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum Error {
    #[error("no supported Rainy 75 RT keyboard found")]
    DeviceNotFound,

    #[error("HID device at path '{0}' not found or does not match Rainy 75 RT")]
    DevicePathNotFound(String),

    #[error("permission denied accessing Rainy 75 RT: {0}")]
    PermissionDenied(String),

    #[error("client is not connected to a keyboard")]
    NotConnected,

    #[error("keyboard disconnected unexpectedly: {0}")]
    DeviceDisconnected(String),

    #[error("HID request timed out after {attempts} attempt(s) ({timeout_ms} ms per attempt)")]
    Timeout { attempts: u8, timeout_ms: u64 },

    #[error("invalid protocol parameter: {0}")]
    InvalidParameter(String),

    #[error("malformed response frame: {0}")]
    InvalidFrame(String),

    #[error("checksum mismatch: expected 0x{expected:04X}, computed 0x{actual:04X}")]
    ChecksumMismatch { expected: u16, actual: u16 },

    #[error("unexpected response: {0}")]
    UnexpectedResponse(String),

    #[error("HID transport failure: {0}")]
    Transport(String),
}

impl From<TransportError> for Error {
    fn from(value: TransportError) -> Self {
        match value {
            TransportError::PermissionDenied(msg) => Self::PermissionDenied(msg),
            TransportError::Disconnected(msg) => Self::DeviceDisconnected(msg),
            TransportError::Closed => Self::NotConnected,
            TransportError::Io(msg) => Self::Transport(msg),
        }
    }
}
