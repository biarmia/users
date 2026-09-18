#[derive(Debug, Clone, thiserror::Error)]
pub(crate) enum DomainError {
    #[error("invalid data: {message}; field: {field}")]
    InvalidData { message: String, field: String },
    #[error("idempotent data: {message}; field: {field}")]
    IdempotentData { message: String, field: String },
    #[error("aggregate deleted: {message}")]
    AggregateDeleted { message: String },
    #[error("policy: {message}")]
    Policy { message: String },
}

impl DomainError {
    pub(crate) fn invalid_data(message: String, field: String) -> Self {
        Self::InvalidData { message, field }
    }

    pub(crate) fn idempotent_data(message: String, field: String) -> Self {
        Self::IdempotentData { message, field }
    }

    pub(crate) fn aggregate_deleted(message: String) -> Self {
        Self::AggregateDeleted { message }
    }

    pub(crate) fn policy(message: String) -> Self {
        Self::Policy { message }
    }
}

pub(crate) type DomainResult<T> = Result<T, DomainError>;
