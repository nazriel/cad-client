//! Types for emission-factor catalog reads.
use super::ActivityTraitType;
use crate::ids::{EmissionFactorId, EmissionFactorValueId, UncertaintyId, UnitId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
/// An emission factor catalog record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmissionFactor {
    /// hasEnergyDetails.
    #[serde(default)]
    pub has_energy_details: bool,
    /// keyword.
    pub keyword: Option<String>,
    /// attribute.
    pub attribute: Option<String>,
    /// unitId.
    #[schemars(with = "Option<String>")]
    pub unit_id: Option<UnitId>,
    /// id.
    #[schemars(with = "String")]
    pub id: EmissionFactorId,
    /// stageDetail.
    pub stage_detail: Option<EmissionFactorValueStageDetail>,
    /// reportingSplit.
    pub reporting_split: ReportingSplit,
    /// fingerprint.
    pub fingerprint: Option<String>,
    /// activityTraitType.
    pub activity_trait_type: ActivityTraitType,
    /// unitType.
    pub unit_type: Option<String>,
}
/// An emission factor catalog record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmissionFactorValue {
    /// energyCarrier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy_carrier: Option<EnergyCarrier>,
    /// energyOrigin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy_origin: Option<EnergyOrigin>,
    /// energyBasis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy_basis: Option<EnergyBasis>,
    /// energyConversionLhv.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy_conversion_lhv: Option<f64>,
    /// energyConversionHhv.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy_conversion_hhv: Option<f64>,
    /// stage.
    pub stage: EmissionFactorValueStage,
    /// emissionCalculationType.
    pub emission_calculation_type: EmissionCalculationType,
    /// accountingCategory.
    pub accounting_category: AccountingCategory,
    /// CO2EQ.
    #[serde(rename = "CO2EQ")]
    pub co2eq: Option<f64>,
    /// CO2.
    #[serde(rename = "CO2")]
    pub co2: Option<f64>,
    /// CH4.
    #[serde(rename = "CH4")]
    pub ch4: Option<f64>,
    /// N2O.
    #[serde(rename = "N2O")]
    pub n2o: Option<f64>,
    /// HFCS.
    #[serde(rename = "HFCS")]
    pub hfcs: Option<f64>,
    /// PFCS.
    #[serde(rename = "PFCS")]
    pub pfcs: Option<f64>,
    /// SF6.
    #[serde(rename = "SF6")]
    pub sf6: Option<f64>,
    /// NF3.
    #[serde(rename = "NF3")]
    pub nf3: Option<f64>,
    /// OTHERS.
    #[serde(rename = "OTHERS")]
    pub others: Option<f64>,
    /// `BIO_CO2`.
    #[serde(rename = "BIO_CO2")]
    pub bio_co2: Option<f64>,
    /// `BIO_CH4`.
    #[serde(rename = "BIO_CH4")]
    pub bio_ch4: Option<f64>,
    /// id.
    #[schemars(with = "String")]
    pub id: EmissionFactorValueId,
    /// emissionFactorId.
    #[schemars(with = "String")]
    pub emission_factor_id: EmissionFactorId,
    /// uncertaintyId.
    #[schemars(with = "String")]
    pub uncertainty_id: UncertaintyId,
    /// validFrom.
    pub valid_from: String,
    /// validTo.
    pub valid_to: String,
    /// valueCo2EqAggregated.
    pub value_co2_eq_aggregated: Option<f64>,
}
/// Values defined by the emission factor contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum EmissionFactorValueStageDetail {
    /// `NO_DETAIL`.
    #[serde(rename = "NO_DETAIL")]
    NoDetail,
    /// `FULL_DETAIL`.
    #[serde(rename = "FULL_DETAIL")]
    FullDetail,
}
/// Values defined by the emission factor contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum ReportingSplit {
    /// `DEFAULT`.
    #[serde(rename = "DEFAULT")]
    Default,
    /// `MARKET_LOCATION_BASED`.
    #[serde(rename = "MARKET_LOCATION_BASED")]
    MarketLocationBased,
    /// `RADIATIVE_FORCING`.
    #[serde(rename = "RADIATIVE_FORCING")]
    RadiativeForcing,
}
/// Values defined by the emission factor contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum EnergyCarrier {
    /// `ELECTRICITY`.
    #[serde(rename = "ELECTRICITY")]
    Electricity,
    /// `FUEL_GAS`.
    #[serde(rename = "FUEL_GAS")]
    FuelGas,
    /// `FUEL_LIQUID`.
    #[serde(rename = "FUEL_LIQUID")]
    FuelLiquid,
    /// `FUEL_SOLID`.
    #[serde(rename = "FUEL_SOLID")]
    FuelSolid,
    /// `THERMAL`.
    #[serde(rename = "THERMAL")]
    Thermal,
    /// `MIXED_OR_UNKNOWN`.
    #[serde(rename = "MIXED_OR_UNKNOWN")]
    MixedOrUnknown,
}
/// Values defined by the emission factor contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum EnergyOrigin {
    /// `FOSSIL_COAL`.
    #[serde(rename = "FOSSIL_COAL")]
    FossilCoal,
    /// `FOSSIL_GAS`.
    #[serde(rename = "FOSSIL_GAS")]
    FossilGas,
    /// `FOSSIL_OIL`.
    #[serde(rename = "FOSSIL_OIL")]
    FossilOil,
    /// `FOSSIL_OTHER`.
    #[serde(rename = "FOSSIL_OTHER")]
    FossilOther,
    /// `FOSSIL_MIXED_OR_UNKNOWN`.
    #[serde(rename = "FOSSIL_MIXED_OR_UNKNOWN")]
    FossilMixedOrUnknown,
    /// `NUCLEAR`.
    #[serde(rename = "NUCLEAR")]
    Nuclear,
    /// `RENEWABLE_BIO`.
    #[serde(rename = "RENEWABLE_BIO")]
    RenewableBio,
    /// `RENEWABLE_HYDRO`.
    #[serde(rename = "RENEWABLE_HYDRO")]
    RenewableHydro,
    /// `RENEWABLE_SOLAR`.
    #[serde(rename = "RENEWABLE_SOLAR")]
    RenewableSolar,
    /// `RENEWABLE_WIND`.
    #[serde(rename = "RENEWABLE_WIND")]
    RenewableWind,
    /// `RENEWABLE_OTHER`.
    #[serde(rename = "RENEWABLE_OTHER")]
    RenewableOther,
    /// `RENEWABLE_MIXED_OR_UNKNOWN`.
    #[serde(rename = "RENEWABLE_MIXED_OR_UNKNOWN")]
    RenewableMixedOrUnknown,
    /// `MIXED_OR_UNKNOWN`.
    #[serde(rename = "MIXED_OR_UNKNOWN")]
    MixedOrUnknown,
}
/// Values defined by the emission factor contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum EnergyBasis {
    /// `DIRECT`.
    #[serde(rename = "DIRECT")]
    Direct,
    /// `HHV`.
    #[serde(rename = "HHV")]
    Hhv,
    /// `LHV`.
    #[serde(rename = "LHV")]
    Lhv,
}
/// Values defined by the emission factor contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum EmissionFactorValueStage {
    /// `COMBUSTION`.
    #[serde(rename = "COMBUSTION")]
    Combustion,
    /// `ENERGY_AND_FUEL_GENERATION`.
    #[serde(rename = "ENERGY_AND_FUEL_GENERATION")]
    EnergyAndFuelGeneration,
    /// `ENERGY_AND_FUEL_TRANSMISSION_DISTRIBUTION`.
    #[serde(rename = "ENERGY_AND_FUEL_TRANSMISSION_DISTRIBUTION")]
    EnergyAndFuelTransmissionDistribution,
}
/// Values defined by the emission factor contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum EmissionCalculationType {
    /// `DEFAULT`.
    #[serde(rename = "DEFAULT")]
    Default,
    /// `WITH_RADIATIVE_FORCING`.
    #[serde(rename = "WITH_RADIATIVE_FORCING")]
    WithRadiativeForcing,
    /// `WITHOUT_RADIATIVE_FORCING`.
    #[serde(rename = "WITHOUT_RADIATIVE_FORCING")]
    WithoutRadiativeForcing,
    /// `MARKET_BASED`.
    #[serde(rename = "MARKET_BASED")]
    MarketBased,
    /// `LOCATION_BASED`.
    #[serde(rename = "LOCATION_BASED")]
    LocationBased,
}
/// Values defined by the emission factor contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum AccountingCategory {
    /// `FOSSIL`.
    #[serde(rename = "FOSSIL")]
    Fossil,
    /// `LAND_MANAGEMENT`.
    #[serde(rename = "LAND_MANAGEMENT")]
    LandManagement,
    /// `LAND_USE_CHANGE`.
    #[serde(rename = "LAND_USE_CHANGE")]
    LandUseChange,
    /// `LAND_UNDEFINED`.
    #[serde(rename = "LAND_UNDEFINED")]
    LandUndefined,
    /// `REMOVAL_LAND_MANAGEMENT`.
    #[serde(rename = "REMOVAL_LAND_MANAGEMENT")]
    RemovalLandManagement,
    /// `REMOVAL_LAND_USE_CHANGE`.
    #[serde(rename = "REMOVAL_LAND_USE_CHANGE")]
    RemovalLandUseChange,
    /// `REMOVAL_LAND_UNDEFINED`.
    #[serde(rename = "REMOVAL_LAND_UNDEFINED")]
    RemovalLandUndefined,
    /// `GROSS_BIOGENIC`.
    #[serde(rename = "GROSS_BIOGENIC")]
    GrossBiogenic,
    /// `REMOVAL_GROSS_BIOGENIC`.
    #[serde(rename = "REMOVAL_GROSS_BIOGENIC")]
    RemovalGrossBiogenic,
}
/// Kind of dataset supplying factors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DatasetType {
    /// Default factors.
    Default,
    /// Ecoinvent factors.
    Ecoinvent,
    /// EPA factors.
    Epa,
    /// Exiobase factors.
    Exiobase,
    /// Open CEDA factors.
    Openceda,
    /// Custom factors.
    Custom,
}
/// A dataset available to the company.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[allow(clippy::struct_excessive_bools)] // These independent flags come from the API contract.
pub struct Dataset {
    /// Dataset ID.
    #[schemars(with = "String")]
    pub id: crate::ids::DatasetId,
    /// Dataset name.
    pub name: String,
    /// Abbreviated name.
    pub short_name: String,
    /// Whether this is the default.
    pub is_default: bool,
    /// Whether the dataset is integrated.
    pub is_integrated: bool,
    /// Whether the dataset is shared.
    pub is_shared: bool,
    /// Whether the dataset is outdated.
    pub is_outdated: bool,
    /// Dataset factor type.
    pub emission_factor_type: DatasetType,
    /// Associated activity trait.
    pub activity_trait_type: ActivityTraitType,
    /// Owning company when applicable.
    #[schemars(with = "Option<String>")]
    pub company_id: Option<crate::ids::CompanyId>,
}
/// A dataset version.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DatasetVersion {
    /// Dataset version ID.
    #[schemars(with = "String")]
    pub id: crate::ids::DatasetVersionId,
    /// Parent dataset ID.
    #[schemars(with = "String")]
    pub dataset_id: crate::ids::DatasetId,
    /// Version name.
    pub version: String,
    /// Version description.
    pub description: String,
    /// Creation date.
    pub created_on: String,
}
/// A factor with its dataset and calculated factor data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConnectedFactor {
    /// Base factor information.
    #[serde(flatten)]
    pub factor: EmissionFactor,
    /// Associated energy carrier.
    pub energy_carrier: Option<EnergyCarrier>,
    /// Associated energy origin.
    pub energy_origin: Option<EnergyOrigin>,
    /// Energy basis.
    pub energy_basis: Option<EnergyBasis>,
    /// Energy conversion.
    pub energy_conversion: Option<f64>,
    /// Uncertainty identifier.
    #[schemars(with = "String")]
    pub uncertainty_id: UncertaintyId,
    /// Fossil emissions.
    pub fossil_emissions: Option<f64>,
    /// Land emissions.
    pub land_emissions: Option<f64>,
    /// Land removals.
    pub land_removals: Option<f64>,
    /// Gross biogenic emissions.
    pub gross_biogenic_emissions: Option<f64>,
    /// Gross biogenic removals.
    pub gross_biogenic_removals: Option<f64>,
    /// Energy conversion factor.
    pub energy_conversion_factor: Option<f64>,
    /// Similarity, when supplied by the service.
    pub similarity: Option<f64>,
    /// Dataset version ID.
    #[schemars(with = "String")]
    pub dataset_version_id: crate::ids::DatasetVersionId,
    /// Dataset ID.
    #[schemars(with = "String")]
    pub dataset_id: crate::ids::DatasetId,
}
/// A page of factors from connected datasets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConnectedFactorPage {
    /// Total number of factors.
    pub count: u64,
    /// Factors in this page.
    pub emission_factors: Vec<ConnectedFactor>,
}
