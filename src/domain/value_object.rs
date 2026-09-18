use crate::domain::error::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum State {
    Active,
    Deleted,
}

impl TryFrom<&str> for State {
    type Error = DomainError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let lower_value = value;
        match lower_value {
            "active" => Ok(Self::Active),
            "deleted" => Ok(Self::Deleted),
            _ => Err(DomainError::InvalidData {
                message: "invalid state string value".to_string(),
                field: "state".to_string(),
            }),
        }
    }
}

impl From<State> for String {
    fn from(value: State) -> Self {
        match value {
            State::Active => "active".to_string(),
            State::Deleted => "deleted".to_string(),
        }
    }
}
