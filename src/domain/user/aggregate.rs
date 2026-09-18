use crate::domain::{
    error::{DomainError, DomainResult},
    user::{
        event::UserEvent,
        value_object::{Email, UserId, UserRole, UserStatus},
    },
    value_object::State,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct User {
    user_id: UserId,
    email: Email,
    role: UserRole,
    status: UserStatus,
    state: State,
    events: Vec<UserEvent>,
}

impl User {
    pub(crate) fn new_user(user_id: UserId, email: Email) -> Self {
        let mut user = Self {
            user_id,
            email,
            role: UserRole::User,
            status: UserStatus::Pending,
            state: State::Active,
            events: Vec::with_capacity(1),
        };
        user.events.push(UserEvent::registred(&user));
        user
    }

    pub(crate) fn restore_user(
        user_id: UserId,
        email: Email,
        role: UserRole,
        status: UserStatus,
        state: State,
    ) -> Self {
        Self {
            user_id,
            email,
            role,
            status,
            state,
            events: Vec::new(),
        }
    }

    pub(crate) fn user_id(&self) -> &UserId {
        &self.user_id
    }

    pub(crate) fn email(&self) -> &Email {
        &self.email
    }

    pub(crate) fn role(&self) -> &UserRole {
        &self.role
    }

    pub(crate) fn status(&self) -> &UserStatus {
        &self.status
    }

    pub(crate) fn state(&self) -> &State {
        &self.state
    }

    pub(crate) fn events(&self) -> &Vec<UserEvent> {
        &self.events
    }

    pub(crate) fn new_email(&mut self, email: Email) -> DomainResult<()> {
        self.check_state()?;
        self.check_status()?;
        if self.email == email {
            return Err(DomainError::idempotent_data(
                "email is the same".to_string(),
                "email".to_string(),
            ));
        };
        self.email = email;
        self.events.push(UserEvent::email_changed(self));
        Ok(())
    }

    pub(crate) fn new_role(&mut self, role: UserRole) -> DomainResult<()> {
        self.check_state()?;
        self.check_status()?;
        if self.role == role {
            return Err(DomainError::idempotent_data(
                "role is the same".to_string(),
                "role".to_string(),
            ));
        };
        self.role = role;
        self.events.push(UserEvent::role_changed(self));
        Ok(())
    }

    pub(crate) fn activate(&mut self) -> DomainResult<()> {
        self.new_status(UserStatus::Active)?;
        self.events.push(UserEvent::activated(self));
        Ok(())
    }

    pub(crate) fn block(&mut self) -> DomainResult<()> {
        self.new_status(UserStatus::Blocked)?;
        self.events.push(UserEvent::blocked(self));
        Ok(())
    }

    pub(crate) fn freeze(&mut self) -> DomainResult<()> {
        self.new_status(UserStatus::Frozen)?;
        self.events.push(UserEvent::frozen(self));
        Ok(())
    }

    pub(crate) fn delete(&mut self) -> DomainResult<()> {
        self.new_state(State::Deleted)?;
        self.events.push(UserEvent::deleted(self));
        Ok(())
    }

    pub(crate) fn restore(&mut self) -> DomainResult<()> {
        self.new_state(State::Active)?;
        self.events.push(UserEvent::restored(self));
        Ok(())
    }

    fn new_status(&mut self, status: UserStatus) -> DomainResult<()> {
        self.check_state()?;
        if self.status == status {
            return Err(DomainError::idempotent_data(
                "status already has it".to_string(),
                "status".to_string(),
            ));
        };
        self.status = status;
        Ok(())
    }

    fn new_state(&mut self, state: State) -> DomainResult<()> {
        if self.state == state {
            return Err(DomainError::idempotent_data(
                "state already has it".to_string(),
                "state".to_string(),
            ));
        };
        self.state = state;
        Ok(())
    }

    fn check_state(&self) -> DomainResult<()> {
        if self.state == State::Deleted {
            Err(DomainError::aggregate_deleted("user deleted".to_string()))
        } else {
            Ok(())
        }
    }

    fn check_status(&self) -> DomainResult<()> {
        if self.status == UserStatus::Active {
            Ok(())
        } else {
            Err(DomainError::policy("user status is not active".to_string()))
        }
    }
}
