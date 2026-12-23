//! Newtype identifiers for platform resources.
//!
//! The types deliberately expose no `new()` or `Default`: identifiers are
//! minted by the platform, never by a client, and a `Default` that produced a
//! random UUID would silently create a valid-looking but meaningless value in
//! any future `#[derive(Default)]`.

use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

macro_rules! identifier {
    ($name:ident, $description:literal) => {
        #[doc = $description]
        #[derive(
            Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
        )]
        #[serde(transparent)]
        #[repr(transparent)]
        pub struct $name(Uuid);

        impl $name {
            #[must_use]
            pub const fn from_uuid(value: Uuid) -> Self {
                Self(value)
            }

            #[must_use]
            pub const fn as_uuid(&self) -> &Uuid {
                &self.0
            }

            #[must_use]
            pub const fn into_uuid(self) -> Uuid {
                self.0
            }
        }

        impl From<Uuid> for $name {
            fn from(value: Uuid) -> Self {
                Self(value)
            }
        }

        impl From<$name> for Uuid {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl AsRef<Uuid> for $name {
            fn as_ref(&self) -> &Uuid {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(formatter)
            }
        }

        impl FromStr for $name {
            type Err = uuid::Error;

            fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
                value.parse().map(Self)
            }
        }
    };
}

identifier!(UserId, "A user identifier.");
identifier!(CompanyId, "A company identifier.");
identifier!(TemplateCompanyId, "A reusable company-template identifier.");
identifier!(ActivityCategoryId, "An activity-category identifier.");
identifier!(ActivityGroupId, "An activity-group identifier.");
identifier!(ReportingPeriodId, "A reporting-period identifier.");
identifier!(
    DuplicationStatusId,
    "An identifier used to poll reporting-period duplication."
);
identifier!(InventoryLineId, "An inventory-line identifier.");
identifier!(DocumentId, "A document identifier.");
identifier!(CustomFieldId, "A custom-field identifier.");
identifier!(CustomOptionId, "A custom-option identifier.");
identifier!(ReportId, "A report identifier.");
identifier!(ReportFileId, "A report file identifier.");
identifier!(ReportTemplateId, "A report template identifier.");
identifier!(ReportThemeId, "A report theme identifier.");
identifier!(DisclosureId, "A disclosure identifier.");
identifier!(DisclosureResponseId, "A disclosure response identifier.");
identifier!(BenchmarkId, "A benchmark identifier.");
identifier!(
    OrganizationalUnitId,
    "An organizational-unit identifier used when creating reports."
);
identifier!(StatusId, "A status identifier.");
identifier!(StatusGroupId, "A status-group identifier.");
identifier!(StatusSetId, "A status-set identifier.");
identifier!(TargetId, "A target identifier.");
identifier!(TargetSetId, "A target-set identifier.");
identifier!(UnitId, "A measurement-unit identifier.");
identifier!(UnitClassId, "A unit-class identifier.");
identifier!(UncertaintyId, "An uncertainty identifier.");
identifier!(SimulationId, "A simulation identifier.");
identifier!(SimulationActionId, "A simulation action identifier.");
identifier!(SimulationGroupId, "A simulation group identifier.");
identifier!(
    SimulationManipulationId,
    "A simulation manipulation identifier."
);
identifier!(SimulationResultId, "A simulation result identifier.");
identifier!(BusinessMetricId, "A business metric identifier.");
identifier!(BusinessMetricValueId, "A business metric value identifier.");
identifier!(ImportId, "An import identifier.");
identifier!(ImportSheetMappingId, "An import sheet-mapping identifier.");
identifier!(ImportValueMappingId, "An import value-mapping identifier.");

identifier!(ProductId, "A product identifier.");
identifier!(AllocationKeyId, "An allocation-key identifier.");

identifier!(RiskUnitId, "A risk-unit identifier.");
identifier!(RiskResultId, "A risk-result identifier.");
identifier!(SystemThemeId, "A system-theme identifier.");
identifier!(ImageId, "An image identifier.");

identifier!(CommentId, "A comment identifier.");
identifier!(RecordId, "A record identifier.");

identifier!(RequestItemId, "A data request item identifier.");
identifier!(PublisherId, "An emission-factor publisher identifier.");
identifier!(PublicationId, "An emission-factor publication identifier.");
identifier!(DatasetId, "An emission-factor dataset identifier.");
identifier!(
    DatasetVersionId,
    "An emission-factor dataset-version identifier."
);
identifier!(EmissionFactorId, "An emission-factor identifier.");
identifier!(FormulaId, "A formula identifier.");
identifier!(FormulaTermValueId, "A formula-term value identifier.");
identifier!(SelectionId, "A selection identifier.");

identifier!(MatchingRequestId, "A bulk matching request identifier.");
identifier!(MatchingResultId, "A bulk matching result identifier.");

identifier!(
    EmissionFactorValueId,
    "An emission factor value identifier."
);
