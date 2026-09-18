use uuid::Uuid;

use crate::domain::error::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UserId(Uuid);

impl From<Uuid> for UserId {
    fn from(value: Uuid) -> Self {
        Self(value)
    }
}

impl From<&Uuid> for UserId {
    fn from(value: &Uuid) -> Self {
        Self(value.to_owned())
    }
}

impl From<UserId> for Uuid {
    fn from(value: UserId) -> Self {
        value.0
    }
}

impl From<&UserId> for Uuid {
    fn from(value: &UserId) -> Self {
        value.0.to_owned()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Email(String);

impl TryFrom<String> for Email {
    type Error = DomainError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(Self(value))
    }
}

impl TryFrom<&str> for Email {
    type Error = DomainError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Ok(Self(value.into()))
    }
}

impl From<Email> for String {
    fn from(value: Email) -> Self {
        value.0
    }
}

impl From<&Email> for String {
    fn from(value: &Email) -> Self {
        value.0.clone()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UserRole {
    Admin,
    User,
}

impl TryFrom<&str> for UserRole {
    type Error = DomainError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let lower_value = value;
        match lower_value {
            "admin" => Ok(Self::Admin),
            "user" => Ok(Self::User),
            _ => Err(DomainError::invalid_data(
                "invalid user role string value".to_string(),
                "role".to_string(),
            )),
        }
    }
}

impl From<UserRole> for String {
    fn from(value: UserRole) -> Self {
        match value {
            UserRole::Admin => "admin".to_string(),
            UserRole::User => "user".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UserStatus {
    Pending,
    Active,
    Blocked,
    Frozen,
}

impl TryFrom<&str> for UserStatus {
    type Error = DomainError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let lower_value = value;
        match lower_value {
            "pending" => Ok(Self::Pending),
            "active" => Ok(Self::Active),
            "blocked" => Ok(Self::Blocked),
            "frozen" => Ok(Self::Frozen),
            _ => Err(DomainError::invalid_data(
                "invalid user status string value".to_string(),
                "status".into(),
            )),
        }
    }
}

impl From<UserStatus> for String {
    fn from(value: UserStatus) -> Self {
        match value {
            UserStatus::Pending => "pending".to_string(),
            UserStatus::Active => "active".to_string(),
            UserStatus::Blocked => "blocked".to_string(),
            UserStatus::Frozen => "frozen".to_string(),
        }
    }
}
