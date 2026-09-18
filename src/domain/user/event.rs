use crate::domain::{
    user::{
        aggregate::User,
        value_object::{Email, UserId, UserRole, UserStatus},
    },
    value_object::State,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum UserEvent {
    Registred {
        user_id: UserId,
        email: Email,
        role: UserRole,
        status: UserStatus,
        state: State,
    },
    EmailChanged {
        user_id: UserId,
        email: Email,
    },
    RoleChanged {
        user_id: UserId,
        role: UserRole,
    },
    Activated {
        user_id: UserId,
    },
    Blocked {
        user_id: UserId,
    },
    Frozen {
        user_id: UserId,
    },
    Deleted {
        user_id: UserId,
    },
    Restored {
        user_id: UserId,
    },
}

impl UserEvent {
    pub(crate) fn registred(user: &User) -> Self {
        Self::Registred {
            user_id: *user.user_id(),
            email: user.email().clone(),
            role: *user.role(),
            status: *user.status(),
            state: *user.state(),
        }
    }

    pub(crate) fn email_changed(user: &User) -> Self {
        Self::EmailChanged {
            user_id: *user.user_id(),
            email: user.email().clone(),
        }
    }

    pub(crate) fn role_changed(user: &User) -> Self {
        Self::RoleChanged {
            user_id: *user.user_id(),
            role: *user.role(),
        }
    }

    pub(crate) fn activated(user: &User) -> Self {
        Self::Activated {
            user_id: *user.user_id(),
        }
    }

    pub(crate) fn blocked(user: &User) -> Self {
        Self::Activated {
            user_id: *user.user_id(),
        }
    }

    pub(crate) fn frozen(user: &User) -> Self {
        Self::Activated {
            user_id: *user.user_id(),
        }
    }

    pub(crate) fn deleted(user: &User) -> Self {
        Self::Activated {
            user_id: *user.user_id(),
        }
    }

    pub(crate) fn restored(user: &User) -> Self {
        Self::Activated {
            user_id: *user.user_id(),
        }
    }
}
