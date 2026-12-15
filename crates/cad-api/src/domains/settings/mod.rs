//! Company theme settings.
use crate::{
    Client, CompanyScoped, Result,
    client::ClientCore,
    ids::{ImageId, SystemThemeId},
    protocol::RequestSpec,
};
use reqwest::Method;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A stored theme image.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ImageDetails {
    /// Image ID.
    #[schemars(with = "String")]
    pub id: ImageId,
    /// Image URL when available.
    pub url: Option<String>,
}
/// Editable system-theme fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SystemThemeInput {
    /// Primary color.
    pub primary_color: String,
    /// Text color.
    pub text_color: String,
    /// Whether to show only the logo.
    pub is_logo_only: bool,
    /// Contact email, or an empty string.
    #[serde(default)]
    pub contact_email: String,
    /// Support URL.
    #[serde(default)]
    pub support_url: String,
    /// Favicon URL.
    #[serde(default)]
    pub favicon_url: String,
    /// Logo image, if present.
    pub logo: Option<ImageDetails>,
}
/// A system theme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SystemTheme {
    /// System theme ID.
    #[schemars(with = "String")]
    pub id: SystemThemeId,
    /// Primary color.
    pub primary_color: String,
    /// Text color.
    pub text_color: String,
    /// Whether to show only the logo.
    pub is_logo_only: bool,
    /// Contact email.
    #[serde(default)]
    pub contact_email: String,
    /// Support URL.
    #[serde(default)]
    pub support_url: String,
    /// Favicon URL.
    #[serde(default)]
    pub favicon_url: String,
    /// Whether logo colors are inverted.
    #[serde(default)]
    pub invert_logo_colors: bool,
    /// Logo image.
    pub logo: Option<ImageDetails>,
}
/// Theme colors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ThemeColors {
    /// Text color.
    pub text_color: String,
    /// Primary color.
    pub primary_color: String,
}
fn default_logo_url() -> String {
    "https://app.carbonaltdelete.eu/en/assets/img/logo.png".into()
}
/// Effective company theme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    /// Theme colors.
    pub colors: ThemeColors,
    /// Logo URL.
    #[serde(default = "default_logo_url")]
    pub logo_url: String,
    /// Company name.
    pub company_name: String,
    /// Whether only the logo is shown.
    pub show_logo_only: bool,
    /// Contact email.
    pub contact_email: String,
    /// Support URL.
    pub support_url: String,
    /// Favicon URL, if configured.
    pub favicon_url: Option<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateWire<'a> {
    id: SystemThemeId,
    #[serde(flatten)]
    input: &'a SystemThemeInput,
}
mod requests {
    use super::{
        Method, RequestSpec, SystemTheme, SystemThemeId, SystemThemeInput, Theme, UpdateWire,
    };
    const THEMES: &str = "/api/settings/v1/system-themes";
    pub(super) fn list() -> RequestSpec<(), Vec<SystemTheme>> {
        RequestSpec::new(Method::GET, THEMES, None, None)
    }
    pub(super) fn update(
        id: SystemThemeId,
        input: &SystemThemeInput,
    ) -> RequestSpec<UpdateWire<'_>, SystemTheme> {
        RequestSpec::new(
            Method::PUT,
            format!("{THEMES}/{id}"),
            None,
            Some(UpdateWire { id, input }),
        )
    }
    pub(super) fn theme() -> RequestSpec<(), Theme> {
        RequestSpec::new(Method::GET, "/api/settings/v1/theme", None, None)
    }
}
/// Company theme settings operations.
#[derive(Clone, Copy)]
pub struct Settings<'a> {
    core: &'a ClientCore,
}
impl Settings<'_> {
    /// List system themes.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn list_system_themes(&self) -> Result<Vec<SystemTheme>> {
        self.core.execute(requests::list()).await
    }
    /// Replace a system theme.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn update_system_theme(
        &self,
        id: SystemThemeId,
        input: &SystemThemeInput,
    ) -> Result<SystemTheme> {
        self.core.execute(requests::update(id, input)).await
    }
    /// Read the effective company theme.
    /// # Errors
    /// Returns an error when the request fails.
    pub async fn read_theme(&self) -> Result<Theme> {
        self.core.execute(requests::theme()).await
    }
}
impl Client<CompanyScoped> {
    /// Access theme settings.
    #[must_use]
    pub fn settings(&self) -> Settings<'_> {
        Settings { core: self.core() }
    }
}
#[cfg(test)]
mod tests;
