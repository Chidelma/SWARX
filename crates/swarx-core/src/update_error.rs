use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateError {
    UnreadableAnswer(String),
    MissingPackage(String),
    UntrustedAddress(String),
}

impl fmt::Display for UpdateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnreadableAnswer(reason) => write!(
                formatter,
                "GitHub sent an answer Swarx cannot read: {reason}"
            ),
            Self::MissingPackage(name) => write!(formatter, "the newest release has no {name}"),
            Self::UntrustedAddress(url) => write!(
                formatter,
                "the package is not on Swarx's GitHub page: {url}"
            ),
        }
    }
}

impl std::error::Error for UpdateError {}
