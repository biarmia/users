use crate::domain::{
    error::DomainResult,
    user::{aggregate::User, value_object::Email},
};

#[async_trait::async_trait]
pub(crate) trait UserRepository {
    async fn by_email(&mut self, email: Email) -> DomainResult<Option<User>>;
}
