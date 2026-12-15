use std::io;

#[derive(Debug, thiserror::Error)]
pub enum ProbeError {
    #[error("could not read the system value {name}: {source}")]
    SystemCall {
        name: String,
        #[source]
        source: io::Error,
    },
    #[error("could not read {path}: {source}")]
    File {
        path: String,
        #[source]
        source: io::Error,
    },
    #[error("the system value {name} is not valid: {detail}")]
    InvalidValue { name: String, detail: String },
    #[error("{message}")]
    Unavailable { message: String },
}

impl ProbeError {
    #[must_use]
    pub fn last_system_error(name: &str) -> Self {
        Self::SystemCall {
            name: name.to_owned(),
            source: io::Error::last_os_error(),
        }
    }

    #[must_use]
    pub fn file(path: &str, source: io::Error) -> Self {
        Self::File {
            path: path.to_owned(),
            source,
        }
    }

    #[must_use]
    pub fn unavailable(message: &str) -> Self {
        Self::Unavailable {
            message: message.to_owned(),
        }
    }

    #[must_use]
    pub fn invalid_value(name: &str, detail: &str) -> Self {
        Self::InvalidValue {
            name: name.to_owned(),
            detail: detail.to_owned(),
        }
    }
}
