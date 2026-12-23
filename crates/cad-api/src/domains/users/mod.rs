//! User lookups and company-scoped user creation.

#[cfg(test)]
mod tests;

use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    Client, CompanyScoped, Connected, Result,
    client::ClientCore,
    ids::{CompanyId, UserId},
    protocol::RequestSpec,
};

const USERS_PATH: &str = "/api/accounts/v1/users";
const USER_PATH: &str = "/api/accounts/v1/users/{userId}";

mod requests {
    use super::{
        CompanyId, CreatedUser, Method, RequestSpec, USER_PATH, USERS_PATH, UpdatedUser, User,
        UserCreate, UserId,
    };
    use serde::Serialize;

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct CreateBody<'a> {
        #[serde(flatten)]
        input: &'a UserCreate,
        company_id: CompanyId,
    }

    pub(super) fn create(
        input: &UserCreate,
        company_id: CompanyId,
    ) -> RequestSpec<impl Serialize + '_, CreatedUser> {
        RequestSpec::new(
            Method::POST,
            USERS_PATH,
            None,
            Some(CreateBody { input, company_id }),
        )
    }

    #[derive(Serialize)]
    struct UpdateBody<'a> {
        #[serde(flatten)]
        input: &'a UserCreate,
        id: UserId,
    }

    pub(super) fn update(
        id: UserId,
        input: &UserCreate,
    ) -> RequestSpec<impl Serialize + '_, UpdatedUser> {
        RequestSpec::new(
            Method::PUT,
            USER_PATH.replace("{userId}", &id.to_string()),
            None,
            Some(UpdateBody { input, id }),
        )
    }

    pub(super) fn get(user_id: UserId) -> RequestSpec<(), User> {
        RequestSpec::new(
            Method::GET,
            USER_PATH.replace("{userId}", &user_id.to_string()),
            None,
            None,
        )
    }
}

/// A platform user, as far as the client reads it.
///
/// The response carries more fields than these; they are ignored.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct User {
    pub id: UserId,
    pub email: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
}

/// Language used for a user account.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum UserLanguage {
    Cs,
    Da,
    De,
    #[default]
    En,
    EnGb,
    EnUs,
    Es,
    Fi,
    Fr,
    It,
    Nl,
    Pt,
    Sv,
}

/// Input for creating a user in the selected company.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UserCreate {
    pub first_name: String,
    pub last_name: String,
    #[serde(deserialize_with = "required_email")]
    pub email: RequiredEmail,
    pub is_admin: bool,
    pub is_readonly: bool,
    pub is_readonly_limited: bool,
    #[serde(default)]
    pub language: UserLanguage,
}

fn required_email<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<RequiredEmail, D::Error> {
    RequiredEmail::deserialize(deserializer)
}

/// A required email field that can explicitly be null.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct RequiredEmail(pub Option<String>);

/// Account returned after user creation.
#[allow(clippy::struct_excessive_bools)] // The API exposes separate account flags.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreatedUser {
    #[schemars(with = "String")]
    pub id: UserId,
    #[schemars(with = "String")]
    pub company_id: CompanyId,
    pub first_name: String,
    pub last_name: String,
    pub email: Option<String>,
    pub is_admin: bool,
    pub is_readonly: bool,
    pub is_readonly_limited: bool,
    #[serde(default)]
    pub language: UserLanguage,
    pub is_consultant: bool,
    pub status: UserStatus,
    pub login_security: LoginSecurity,
}

/// Account returned after user update.
#[allow(clippy::struct_excessive_bools)] // Separate account flags are part of the API contract.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdatedUser {
    #[schemars(with = "String")]
    pub id: UserId,
    #[schemars(with = "String")]
    pub company_id: CompanyId,
    pub first_name: String,
    pub last_name: String,
    pub email: Option<String>,
    pub is_admin: bool,
    pub is_readonly: bool,
    pub is_readonly_limited: bool,
    #[serde(default)]
    pub language: UserLanguage,
    pub is_consultant: bool,
    pub status: UserStatus,
}

/// User account lifecycle status.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum UserStatus {
    Active,
    Inactive,
    Invited,
    NoAccess,
    Deleted,
}

/// Login security configured for a user.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LoginSecurity {
    Password,
    PasswordAndMfa,
    Sso,
    SsoAndMfa,
}

/// User API bound to an authenticated session.
#[derive(Clone, Copy)]
pub struct Users<'client> {
    core: &'client ClientCore,
}

impl<'client> Users<'client> {
    pub(crate) const fn new(core: &'client ClientCore) -> Self {
        Self { core }
    }

    /// Reads one user by ID.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error`] for transport, protocol, authentication, or API failures.
    pub async fn get(&self, user_id: UserId) -> Result<User> {
        self.core.execute(requests::get(user_id)).await
    }
}

impl Client<Connected> {
    /// Accesses user operations.
    #[must_use]
    pub fn users(&self) -> Users<'_> {
        Users::new(self.core())
    }
}

impl Client<CompanyScoped> {
    /// Creates a user in the selected company.
    ///
    /// # Errors
    /// Returns an error when the request or the API fails.
    pub async fn create_user(&self, input: &UserCreate) -> Result<CreatedUser> {
        self.core()
            .execute(requests::create(input, self.company_id()))
            .await
    }

    /// Replaces a user's editable fields.
    ///
    /// # Errors
    /// Returns an error when the request or the API fails.
    pub async fn update_user(&self, id: UserId, input: &UserCreate) -> Result<UpdatedUser> {
        self.core().execute(requests::update(id, input)).await
    }

    /// Accesses user operations.
    #[must_use]
    pub fn users(&self) -> Users<'_> {
        Users::new(self.core())
    }
}
