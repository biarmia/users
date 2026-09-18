use crate::domain::{
    error::{DomainError, DomainResult},
    user::{
        adapter::repository::UserRepository,
        aggregate::User,
        value_object::{Email, UserRole, UserStatus},
    },
    value_object::State,
};

pub(crate) struct UniquenessUserEmailService<R>
where
    R: UserRepository,
{
    repo: R,
}

impl<R> UniquenessUserEmailService<R>
where
    R: UserRepository,
{
    pub(crate) fn new(repo: R) -> Self {
        Self { repo }
    }

    pub(crate) async fn validate_email(&mut self, email: Email) -> DomainResult<()> {
        if self.repo.by_email(email).await?.is_some() {
            Ok(())
        } else {
            Err(DomainError::invalid_data(
                "email already has use".to_string(),
                "email".to_string(),
            ))
        }
    }
}

pub(crate) struct UserPolicyService;

impl UserPolicyService {
    pub(crate) fn new() -> Self {
        Self {}
    }

    pub(crate) fn can_edit_self(&self, user: &User) -> DomainResult<()> {
        self.check_status(user)?;
        Ok(())
    }

    pub(crate) fn can_edit_other(&self, user: &User) -> DomainResult<()> {
        self.check_state(user)?;
        self.check_status(user)?;
        self.check_role(user)?;
        Ok(())
    }

    fn check_state(&self, user: &User) -> DomainResult<()> {
        if *user.state() == State::Deleted {
            Err(DomainError::policy("you deleted".to_string()))
        } else {
            Ok(())
        }
    }

    fn check_status(&self, user: &User) -> DomainResult<()> {
        if *user.status() != UserStatus::Active {
            Err(DomainError::policy("you status is not active".to_string()))
        } else {
            Ok(())
        }
    }

    fn check_role(&self, user: &User) -> DomainResult<()> {
        if *user.role() != UserRole::Admin {
            Err(DomainError::policy("you are not administrator".to_string()))
        } else {
            Ok(())
        }
    }
}
