//! Typed inventory measurements, formulas, and result models.
use crate::ids::{
    ActivityCategoryId, CustomFieldId, CustomOptionId, DatasetId, DatasetVersionId,
    EmissionFactorId, FormulaId, FormulaTermValueId, InventoryLineId, OrganizationalUnitId,
    ReportingPeriodId, SelectionId, UncertaintyId, UnitId,
};
use jiff::{Timestamp, civil::Date};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `ActivityCategoryType` as defined by the platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum ActivityCategoryType {
    /// `STATIONARY_COMBUSTION`.
    #[serde(rename = "STATIONARY_COMBUSTION")]
    StationaryCombustion,
    /// `MOBILE_COMBUSTION`.
    #[serde(rename = "MOBILE_COMBUSTION")]
    MobileCombustion,
    /// `PROCESS_EMISSIONS`.
    #[serde(rename = "PROCESS_EMISSIONS")]
    ProcessEmissions,
    /// `FUGITIVE_EMISSIONS`.
    #[serde(rename = "FUGITIVE_EMISSIONS")]
    FugitiveEmissions,
    /// `PURCHASED_ELECTRICITY`.
    #[serde(rename = "PURCHASED_ELECTRICITY")]
    PurchasedElectricity,
    /// `PURCHASED_STEAM_HEAT_COOLING`.
    #[serde(rename = "PURCHASED_STEAM_HEAT_COOLING")]
    PurchasedSteamHeatCooling,
    /// `PURCHASED_GOODS_AND_SERVICES`.
    #[serde(rename = "PURCHASED_GOODS_AND_SERVICES")]
    PurchasedGoodsAndServices,
    /// `CAPITAL_GOODS`.
    #[serde(rename = "CAPITAL_GOODS")]
    CapitalGoods,
    /// `FUEL_AND_ENERGY_RELATED_ACTIVITIES`.
    #[serde(rename = "FUEL_AND_ENERGY_RELATED_ACTIVITIES")]
    FuelAndEnergyRelatedActivities,
    /// `UPSTREAM_TRANSPORT_AND_DISTRIBUTION`.
    #[serde(rename = "UPSTREAM_TRANSPORT_AND_DISTRIBUTION")]
    UpstreamTransportAndDistribution,
    /// `WASTE_GENERATED_IN_OPERATIONS`.
    #[serde(rename = "WASTE_GENERATED_IN_OPERATIONS")]
    WasteGeneratedInOperations,
    /// `BUSINESS_TRAVEL`.
    #[serde(rename = "BUSINESS_TRAVEL")]
    BusinessTravel,
    /// `EMPLOYEE_COMMUTING`.
    #[serde(rename = "EMPLOYEE_COMMUTING")]
    EmployeeCommuting,
    /// `UPSTREAM_LEASED_ASSETS`.
    #[serde(rename = "UPSTREAM_LEASED_ASSETS")]
    UpstreamLeasedAssets,
    /// `DOWNSTREAM_TRANSPORT_AND_DISTRIBUTION`.
    #[serde(rename = "DOWNSTREAM_TRANSPORT_AND_DISTRIBUTION")]
    DownstreamTransportAndDistribution,
    /// `PROCESSING_OF_SOLD_PRODUCTS`.
    #[serde(rename = "PROCESSING_OF_SOLD_PRODUCTS")]
    ProcessingOfSoldProducts,
    /// `USE_OF_SOLD_PRODUCTS`.
    #[serde(rename = "USE_OF_SOLD_PRODUCTS")]
    UseOfSoldProducts,
    /// `END_OF_LIFE_OF_SOLD_PRODUCTS`.
    #[serde(rename = "END_OF_LIFE_OF_SOLD_PRODUCTS")]
    EndOfLifeOfSoldProducts,
    /// `DOWNSTREAM_LEASED_ASSETS`.
    #[serde(rename = "DOWNSTREAM_LEASED_ASSETS")]
    DownstreamLeasedAssets,
    /// `FRANCHISES`.
    #[serde(rename = "FRANCHISES")]
    Franchises,
    /// `INVESTMENTS`.
    #[serde(rename = "INVESTMENTS")]
    Investments,
    /// `CUSTOM`.
    #[serde(rename = "CUSTOM")]
    Custom,
}

/// `RemoveStatusInput` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemoveStatusInput {
    /// `entity`.
    #[serde(rename = "entity")]
    pub entity: StatusCode,
}

/// `InventoryLineCreate` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InventoryLineCreate {
    /// `reportingPeriodId`.
    #[serde(rename = "reportingPeriodId")]
    #[schemars(with = "String")]
    pub reporting_period_id: ReportingPeriodId,
    /// `organizationalUnitId`.
    #[serde(rename = "organizationalUnitId")]
    #[schemars(with = "String")]
    pub organizational_unit_id: OrganizationalUnitId,
    /// `tradedFromOrganizationalUnitId`.
    #[serde(rename = "tradedFromOrganizationalUnitId")]
    #[schemars(with = "Option<String>")]
    pub traded_from_organizational_unit_id: Option<OrganizationalUnitId>,
    /// `activityCategoryId`.
    #[serde(rename = "activityCategoryId")]
    #[schemars(with = "Option<String>")]
    pub activity_category_id: Option<ActivityCategoryId>,
    /// `parentActivityCategoryId`.
    #[serde(rename = "parentActivityCategoryId")]
    #[schemars(with = "Option<String>")]
    pub parent_activity_category_id: Option<ActivityCategoryId>,
    /// `dateGranularity`.
    #[serde(rename = "dateGranularity")]
    pub date_granularity: DateGranularity,
    /// `showAsRange`.
    #[serde(rename = "showAsRange")]
    pub show_as_range: bool,
    /// `startDate`.
    #[serde(rename = "startDate")]
    #[schemars(schema_with = "crate::temporal_schema::date")]
    pub start_date: Date,
    /// `endDate`.
    #[serde(rename = "endDate")]
    #[schemars(schema_with = "crate::temporal_schema::date")]
    pub end_date: Date,
    /// `keyword`.
    #[serde(rename = "keyword")]
    pub keyword: Option<String>,
    /// `attribute`.
    #[serde(rename = "attribute")]
    pub attribute: Option<String>,
    /// `unitId`.
    #[serde(rename = "unitId")]
    #[schemars(with = "Option<String>")]
    pub unit_id: Option<UnitId>,
    /// `description`.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// `datasetId`.
    #[serde(rename = "datasetId")]
    #[schemars(with = "Option<String>")]
    pub dataset_id: Option<DatasetId>,
    /// `datasetVersionId`.
    #[serde(rename = "datasetVersionId")]
    #[schemars(with = "Option<String>")]
    pub dataset_version_id: Option<DatasetVersionId>,
    /// `emissionFactorId`.
    #[serde(rename = "emissionFactorId")]
    #[schemars(with = "Option<String>")]
    pub emission_factor_id: Option<EmissionFactorId>,
    /// `volumeUncertaintyId`.
    #[serde(rename = "volumeUncertaintyId")]
    #[schemars(with = "Option<String>")]
    pub volume_uncertainty_id: Option<UncertaintyId>,
    /// `formulaId`.
    #[serde(rename = "formulaId")]
    #[schemars(with = "Option<String>")]
    pub formula_id: Option<FormulaId>,
    /// `status`.
    #[serde(rename = "status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<EntityStatus>,
}

/// `DateGranularity` as defined by the platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum DateGranularity {
    /// `YEAR`.
    #[serde(rename = "YEAR")]
    Year,
    /// `MONTH`.
    #[serde(rename = "MONTH")]
    Month,
    /// `DAY`.
    #[serde(rename = "DAY")]
    Day,
}

/// `EnergyBasis` as defined by the platform.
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

/// `EnergyCarrier` as defined by the platform.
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

/// `EnergyOrigin` as defined by the platform.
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

/// `EntityStatus` as defined by the platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum EntityStatus {
    /// `DRAFT`.
    #[serde(rename = "DRAFT")]
    Draft,
    /// `ACTIVE`.
    #[serde(rename = "ACTIVE")]
    Active,
    /// `DELETED`.
    #[serde(rename = "DELETED")]
    Deleted,
}

/// `Formula` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Formula {
    /// `description`.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// `expression`.
    #[serde(rename = "expression")]
    pub expression: Option<String>,
    /// `formulaType`.
    #[serde(rename = "formulaType")]
    pub formula_type: FormulaType,
    /// `id`.
    #[serde(rename = "id")]
    #[schemars(with = "String")]
    pub id: FormulaId,
}

/// `FormulaTermValue` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FormulaTermValue {
    /// `value`.
    #[serde(rename = "value")]
    pub value: Option<FormulaTermScalar>,
    /// `unitId`.
    #[serde(rename = "unitId", default, skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub unit_id: Option<UnitId>,
    /// `name`.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// `measurementId`.
    #[serde(rename = "measurementId")]
    #[schemars(with = "Option<String>")]
    pub measurement_id: Option<InventoryLineId>,
    /// `id`.
    #[serde(rename = "id")]
    #[schemars(with = "String")]
    pub id: FormulaTermValueId,
}

/// `FormulaType` as defined by the platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum FormulaType {
    /// `SINGLE`.
    #[serde(rename = "SINGLE")]
    Single,
    /// `LOAD_DISTANCE_COUNT`.
    #[serde(rename = "LOAD_DISTANCE_COUNT")]
    LoadDistanceCount,
    /// `LOAD_LOCATION_COUNT`.
    #[serde(rename = "LOAD_LOCATION_COUNT")]
    LoadLocationCount,
    /// `DISTANCE_COUNT`.
    #[serde(rename = "DISTANCE_COUNT")]
    DistanceCount,
    /// `LOCATION_COUNT`.
    #[serde(rename = "LOCATION_COUNT")]
    LocationCount,
    /// `AMOUNT_AMORTIZATION`.
    #[serde(rename = "AMOUNT_AMORTIZATION")]
    AmountAmortization,
}

/// `GreenhouseGasSplit` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct GreenhouseGasSplit {
    /// `factor`.
    #[serde(rename = "factor", default, skip_serializing_if = "Option::is_none")]
    pub factor: Option<f64>,
    /// `value`.
    #[serde(rename = "value", default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
}

/// `GreenhouseGasesCache` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct GreenhouseGasesCache {
    /// `CO2EQ_AGGREGATED`.
    #[serde(
        rename = "CO2EQ_AGGREGATED",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub co2eq_aggregated: Option<GreenhouseGasSplit>,
    /// `CO2EQ`.
    #[serde(rename = "CO2EQ", default, skip_serializing_if = "Option::is_none")]
    pub co2eq: Option<GreenhouseGasSplit>,
    /// `CO2`.
    #[serde(rename = "CO2", default, skip_serializing_if = "Option::is_none")]
    pub co2: Option<GreenhouseGasSplit>,
    /// `CH4`.
    #[serde(rename = "CH4", default, skip_serializing_if = "Option::is_none")]
    pub ch4: Option<GreenhouseGasSplit>,
    /// `N2O`.
    #[serde(rename = "N2O", default, skip_serializing_if = "Option::is_none")]
    pub n2o: Option<GreenhouseGasSplit>,
    /// `HFCS`.
    #[serde(rename = "HFCS", default, skip_serializing_if = "Option::is_none")]
    pub hfcs: Option<GreenhouseGasSplit>,
    /// `PFCS`.
    #[serde(rename = "PFCS", default, skip_serializing_if = "Option::is_none")]
    pub pfcs: Option<GreenhouseGasSplit>,
    /// `SF6`.
    #[serde(rename = "SF6", default, skip_serializing_if = "Option::is_none")]
    pub sf6: Option<GreenhouseGasSplit>,
    /// `NF3`.
    #[serde(rename = "NF3", default, skip_serializing_if = "Option::is_none")]
    pub nf3: Option<GreenhouseGasSplit>,
    /// `OTHERS`.
    #[serde(rename = "OTHERS", default, skip_serializing_if = "Option::is_none")]
    pub others: Option<GreenhouseGasSplit>,
    /// `BIO_CO2`.
    #[serde(rename = "BIO_CO2", default, skip_serializing_if = "Option::is_none")]
    pub bio_co2: Option<GreenhouseGasSplit>,
    /// `BIO_CH4`.
    #[serde(rename = "BIO_CH4", default, skip_serializing_if = "Option::is_none")]
    pub bio_ch4: Option<GreenhouseGasSplit>,
    /// `included`.
    #[serde(rename = "included")]
    pub included: bool,
    /// `directSplit`.
    #[serde(rename = "directSplit")]
    pub direct_split: bool,
}

/// `InventoryListLine` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct InventoryListLine {
    /// `measurement`.
    #[serde(rename = "measurement")]
    pub measurement: MeasurementWithProps,
    /// `customFields`.
    #[serde(rename = "customFields")]
    pub custom_fields: Vec<OptionMeasurementAssociation>,
    /// `formulaTermValues`.
    #[serde(rename = "formulaTermValues")]
    pub formula_term_values: Vec<FormulaTermValue>,
}

/// `InventoryLineCounts` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct InventoryLineCounts {
    /// `id`.
    #[serde(rename = "id")]
    #[schemars(with = "String")]
    pub id: InventoryLineId,
    /// `countAttachments`.
    #[serde(rename = "countAttachments")]
    pub count_attachments: i64,
    /// `countComments`.
    #[serde(rename = "countComments")]
    pub count_comments: i64,
}

/// `EmissionDetails` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EmissionDetails {
    /// `id`.
    #[serde(rename = "id")]
    #[schemars(with = "String")]
    pub id: InventoryLineId,
    /// `factor`.
    #[serde(rename = "factor")]
    pub factor: Option<f64>,
    /// `alternativeFactor`.
    #[serde(rename = "alternativeFactor")]
    pub alternative_factor: Option<f64>,
    /// `emissions`.
    #[serde(rename = "emissions")]
    pub emissions: Option<f64>,
    /// `alternativeEmissions`.
    #[serde(rename = "alternativeEmissions")]
    pub alternative_emissions: Option<f64>,
}

/// `InventoryBulkPatchItem` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(clippy::option_option)]
pub struct InventoryBulkPatchItem {
    /// `measurement`.
    #[serde(
        rename = "measurement",
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub measurement: Option<Option<Measurement>>,
    /// `customFields`.
    #[serde(
        rename = "customFields",
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub custom_fields: Option<Option<Vec<OptionMeasurementAssociation>>>,
    /// `formulaTermValues`.
    #[serde(
        rename = "formulaTermValues",
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub formula_term_values: Option<Option<Vec<FormulaTermValue>>>,
    /// `validateInput`.
    #[serde(
        rename = "validateInput",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub validate_input: Option<bool>,
}

/// `InventoryLine` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct InventoryLine {
    /// `measurement`.
    #[serde(rename = "measurement")]
    pub measurement: MeasurementWithProps,
    /// `customFields`.
    #[serde(rename = "customFields")]
    pub custom_fields: Vec<OptionMeasurementAssociation>,
    /// `formulaTermValues`.
    #[serde(rename = "formulaTermValues")]
    pub formula_term_values: Vec<FormulaTermValue>,
}

/// `InventoryPage` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct InventoryPage {
    /// `count`.
    #[serde(rename = "count")]
    pub count: i64,
    /// `totalEmissions`.
    #[serde(rename = "totalEmissions")]
    pub total_emissions: Option<f64>,
    /// `inventoryLines`.
    #[serde(rename = "inventoryLines")]
    pub inventory_lines: Vec<InventoryListLine>,
}

/// `InventoryWarningType` as defined by the platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum InventoryWarningType {
    /// `APPLICATION_PERIOD_MISMATCH`.
    #[serde(rename = "APPLICATION_PERIOD_MISMATCH")]
    ApplicationPeriodMismatch,
    /// `DISCONTINUED`.
    #[serde(rename = "DISCONTINUED")]
    Discontinued,
    /// `RETRACTED`.
    #[serde(rename = "RETRACTED")]
    Retracted,
    /// `UPDATE_EXPECTED`.
    #[serde(rename = "UPDATE_EXPECTED")]
    UpdateExpected,
}

/// `LifecycleCacheStage` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct LifecycleCacheStage {
    /// `COMBUSTION`.
    #[serde(rename = "COMBUSTION")]
    pub combustion: GreenhouseGasesCache,
    /// `ENERGY_AND_FUEL_GENERATION`.
    #[serde(rename = "ENERGY_AND_FUEL_GENERATION")]
    pub energy_and_fuel_generation: GreenhouseGasesCache,
    /// `ENERGY_AND_FUEL_TRANSMISSION_DISTRIBUTION`.
    #[serde(rename = "ENERGY_AND_FUEL_TRANSMISSION_DISTRIBUTION")]
    pub energy_and_fuel_transmission_distribution: GreenhouseGasesCache,
}

/// `Measurement` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Measurement {
    /// `reportingPeriodId`.
    #[serde(rename = "reportingPeriodId")]
    #[schemars(with = "String")]
    pub reporting_period_id: ReportingPeriodId,
    /// `organizationalUnitId`.
    #[serde(rename = "organizationalUnitId")]
    #[schemars(with = "String")]
    pub organizational_unit_id: OrganizationalUnitId,
    /// `tradedFromOrganizationalUnitId`.
    #[serde(rename = "tradedFromOrganizationalUnitId")]
    #[schemars(with = "Option<String>")]
    pub traded_from_organizational_unit_id: Option<OrganizationalUnitId>,
    /// `activityCategoryId`.
    #[serde(rename = "activityCategoryId")]
    #[schemars(with = "Option<String>")]
    pub activity_category_id: Option<ActivityCategoryId>,
    /// `parentActivityCategoryId`.
    #[serde(rename = "parentActivityCategoryId")]
    #[schemars(with = "Option<String>")]
    pub parent_activity_category_id: Option<ActivityCategoryId>,
    /// `dateGranularity`.
    #[serde(rename = "dateGranularity")]
    pub date_granularity: DateGranularity,
    /// `showAsRange`.
    #[serde(rename = "showAsRange")]
    pub show_as_range: bool,
    /// `startDate`.
    #[serde(rename = "startDate")]
    #[schemars(schema_with = "crate::temporal_schema::date")]
    pub start_date: Date,
    /// `endDate`.
    #[serde(rename = "endDate")]
    #[schemars(schema_with = "crate::temporal_schema::date")]
    pub end_date: Date,
    /// `keyword`.
    #[serde(rename = "keyword")]
    pub keyword: Option<String>,
    /// `attribute`.
    #[serde(rename = "attribute")]
    pub attribute: Option<String>,
    /// `unitId`.
    #[serde(rename = "unitId")]
    #[schemars(with = "Option<String>")]
    pub unit_id: Option<UnitId>,
    /// `description`.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// `datasetId`.
    #[serde(rename = "datasetId")]
    #[schemars(with = "Option<String>")]
    pub dataset_id: Option<DatasetId>,
    /// `datasetVersionId`.
    #[serde(rename = "datasetVersionId")]
    #[schemars(with = "Option<String>")]
    pub dataset_version_id: Option<DatasetVersionId>,
    /// `emissionFactorId`.
    #[serde(rename = "emissionFactorId")]
    #[schemars(with = "Option<String>")]
    pub emission_factor_id: Option<EmissionFactorId>,
    /// `volumeUncertaintyId`.
    #[serde(rename = "volumeUncertaintyId")]
    #[schemars(with = "Option<String>")]
    pub volume_uncertainty_id: Option<UncertaintyId>,
    /// `formulaId`.
    #[serde(rename = "formulaId")]
    #[schemars(with = "Option<String>")]
    pub formula_id: Option<FormulaId>,
    /// `status`.
    #[serde(rename = "status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<EntityStatus>,
    /// `id`.
    #[serde(rename = "id")]
    #[schemars(with = "String")]
    pub id: InventoryLineId,
}

/// `MeasurementWithProps` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct MeasurementWithProps {
    /// `reportingPeriodId`.
    #[serde(rename = "reportingPeriodId")]
    #[schemars(with = "String")]
    pub reporting_period_id: ReportingPeriodId,
    /// `organizationalUnitId`.
    #[serde(rename = "organizationalUnitId")]
    #[schemars(with = "String")]
    pub organizational_unit_id: OrganizationalUnitId,
    /// `tradedFromOrganizationalUnitId`.
    #[serde(rename = "tradedFromOrganizationalUnitId")]
    #[schemars(with = "Option<String>")]
    pub traded_from_organizational_unit_id: Option<OrganizationalUnitId>,
    /// `activityCategoryId`.
    #[serde(rename = "activityCategoryId")]
    #[schemars(with = "Option<String>")]
    pub activity_category_id: Option<ActivityCategoryId>,
    /// `parentActivityCategoryId`.
    #[serde(rename = "parentActivityCategoryId")]
    #[schemars(with = "Option<String>")]
    pub parent_activity_category_id: Option<ActivityCategoryId>,
    /// `dateGranularity`.
    #[serde(rename = "dateGranularity")]
    pub date_granularity: DateGranularity,
    /// `showAsRange`.
    #[serde(rename = "showAsRange")]
    pub show_as_range: bool,
    /// `startDate`.
    #[serde(rename = "startDate")]
    #[schemars(schema_with = "crate::temporal_schema::date")]
    pub start_date: Date,
    /// `endDate`.
    #[serde(rename = "endDate")]
    #[schemars(schema_with = "crate::temporal_schema::date")]
    pub end_date: Date,
    /// `keyword`.
    #[serde(rename = "keyword")]
    pub keyword: Option<String>,
    /// `attribute`.
    #[serde(rename = "attribute")]
    pub attribute: Option<String>,
    /// `unitId`.
    #[serde(rename = "unitId")]
    #[schemars(with = "Option<String>")]
    pub unit_id: Option<UnitId>,
    /// `description`.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// `datasetId`.
    #[serde(rename = "datasetId")]
    #[schemars(with = "Option<String>")]
    pub dataset_id: Option<DatasetId>,
    /// `datasetVersionId`.
    #[serde(rename = "datasetVersionId")]
    #[schemars(with = "Option<String>")]
    pub dataset_version_id: Option<DatasetVersionId>,
    /// `emissionFactorId`.
    #[serde(rename = "emissionFactorId")]
    #[schemars(with = "Option<String>")]
    pub emission_factor_id: Option<EmissionFactorId>,
    /// `volumeUncertaintyId`.
    #[serde(rename = "volumeUncertaintyId")]
    #[schemars(with = "Option<String>")]
    pub volume_uncertainty_id: Option<UncertaintyId>,
    /// `formulaId`.
    #[serde(rename = "formulaId")]
    #[schemars(with = "Option<String>")]
    pub formula_id: Option<FormulaId>,
    /// `status`.
    #[serde(rename = "status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<EntityStatus>,
    /// `id`.
    #[serde(rename = "id")]
    #[schemars(with = "String")]
    pub id: InventoryLineId,
    /// `energyConsumption`.
    #[serde(
        rename = "energyConsumption",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub energy_consumption: Option<f64>,
    /// `energyConversion`.
    #[serde(
        rename = "energyConversion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub energy_conversion: Option<f64>,
    /// `energyBasis`.
    #[serde(
        rename = "energyBasis",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub energy_basis: Option<EnergyBasis>,
    /// `energyCarrier`.
    #[serde(
        rename = "energyCarrier",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub energy_carrier: Option<EnergyCarrier>,
    /// `energyOrigin`.
    #[serde(
        rename = "energyOrigin",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub energy_origin: Option<EnergyOrigin>,
    /// `warnings`.
    #[serde(rename = "warnings", default, skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<InventoryWarningType>>,
    /// `statusCodes`.
    #[serde(rename = "statusCodes")]
    pub status_codes: Option<Vec<StatusCode>>,
    /// `volume`.
    #[serde(rename = "volume", default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<f64>,
    /// `fossilEmissions`.
    #[serde(rename = "fossilEmissions")]
    pub fossil_emissions: Option<f64>,
    /// `landEmissions`.
    #[serde(rename = "landEmissions")]
    pub land_emissions: Option<f64>,
    /// `landRemovals`.
    #[serde(rename = "landRemovals")]
    pub land_removals: Option<f64>,
    /// `grossBiogenicEmissions`.
    #[serde(rename = "grossBiogenicEmissions")]
    pub gross_biogenic_emissions: Option<f64>,
    /// `grossBiogenicRemovals`.
    #[serde(rename = "grossBiogenicRemovals")]
    pub gross_biogenic_removals: Option<f64>,
    /// `fossilEmissionsFactor`.
    #[serde(rename = "fossilEmissionsFactor")]
    pub fossil_emissions_factor: Option<f64>,
    /// `landEmissionsFactor`.
    #[serde(rename = "landEmissionsFactor")]
    pub land_emissions_factor: Option<f64>,
    /// `landRemovalsFactor`.
    #[serde(rename = "landRemovalsFactor")]
    pub land_removals_factor: Option<f64>,
    /// `grossBiogenicEmissionsFactor`.
    #[serde(rename = "grossBiogenicEmissionsFactor")]
    pub gross_biogenic_emissions_factor: Option<f64>,
    /// `grossBiogenicRemovalsFactor`.
    #[serde(rename = "grossBiogenicRemovalsFactor")]
    pub gross_biogenic_removals_factor: Option<f64>,
    /// `energyCache`.
    #[serde(rename = "energyCache")]
    pub energy_cache: Option<f64>,
    /// `emissionFactorUnitId`.
    #[serde(rename = "emissionFactorUnitId")]
    #[schemars(with = "Option<String>")]
    pub emission_factor_unit_id: Option<UnitId>,
    /// `emissionFactorValueUncertaintyId`.
    #[serde(rename = "emissionFactorValueUncertaintyId")]
    #[schemars(with = "Option<String>")]
    pub emission_factor_value_uncertainty_id: Option<UncertaintyId>,
    /// `activityCategoryType`.
    #[serde(rename = "activityCategoryType")]
    pub activity_category_type: Option<ActivityCategoryType>,
    /// `formulaTermValueResultUnitId`.
    #[serde(rename = "formulaTermValueResultUnitId")]
    #[schemars(with = "Option<String>")]
    pub formula_term_value_result_unit_id: Option<UnitId>,
    /// `originalValues`.
    #[serde(rename = "originalValues")]
    pub original_values: Option<String>,
    /// `isPreferredSource`.
    #[serde(rename = "isPreferredSource")]
    pub is_preferred_source: bool,
    /// `createdAt`.
    #[serde(rename = "createdAt")]
    #[schemars(schema_with = "crate::temporal_schema::timestamp")]
    pub created_at: Timestamp,
}

/// `OptionMeasurementAssociation` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct OptionMeasurementAssociation {
    /// `optionId`.
    #[serde(rename = "optionId")]
    #[schemars(with = "Option<String>")]
    pub option_id: Option<CustomOptionId>,
    /// `fieldId`.
    #[serde(rename = "fieldId")]
    #[schemars(with = "String")]
    pub field_id: CustomFieldId,
    /// `measurementId`.
    #[serde(rename = "measurementId")]
    #[schemars(with = "String")]
    pub measurement_id: InventoryLineId,
}

/// `LifecycleCache` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct LifecycleCache {
    /// `FOSSIL`.
    #[serde(rename = "FOSSIL")]
    pub fossil: LifecycleCacheStage,
    /// `LAND_MANAGEMENT`.
    #[serde(rename = "LAND_MANAGEMENT")]
    pub land_management: LifecycleCacheStage,
    /// `LAND_USE_CHANGE`.
    #[serde(rename = "LAND_USE_CHANGE")]
    pub land_use_change: LifecycleCacheStage,
    /// `LAND_UNDEFINED`.
    #[serde(rename = "LAND_UNDEFINED")]
    pub land_undefined: LifecycleCacheStage,
    /// `REMOVAL_LAND_MANAGEMENT`.
    #[serde(rename = "REMOVAL_LAND_MANAGEMENT")]
    pub removal_land_management: LifecycleCacheStage,
    /// `REMOVAL_LAND_USE_CHANGE`.
    #[serde(rename = "REMOVAL_LAND_USE_CHANGE")]
    pub removal_land_use_change: LifecycleCacheStage,
    /// `REMOVAL_LAND_UNDEFINED`.
    #[serde(rename = "REMOVAL_LAND_UNDEFINED")]
    pub removal_land_undefined: LifecycleCacheStage,
    /// `GROSS_BIOGENIC`.
    #[serde(rename = "GROSS_BIOGENIC")]
    pub gross_biogenic: LifecycleCacheStage,
    /// `REMOVAL_GROSS_BIOGENIC`.
    #[serde(rename = "REMOVAL_GROSS_BIOGENIC")]
    pub removal_gross_biogenic: LifecycleCacheStage,
    /// `emissionFactorSourceInfo`.
    #[serde(rename = "emissionFactorSourceInfo")]
    pub emission_factor_source_info: Option<SourceInfo>,
}

/// `SourceInfo` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SourceInfo {
    /// `publisherShortName`.
    #[serde(rename = "publisherShortName")]
    pub publisher_short_name: String,
    /// `publicationName`.
    #[serde(rename = "publicationName")]
    pub publication_name: String,
    /// `publicationUrl`.
    #[serde(rename = "publicationUrl")]
    pub publication_url: Option<String>,
    /// `unitId`.
    #[serde(rename = "unitId")]
    #[schemars(with = "Option<String>")]
    pub unit_id: Option<UnitId>,
    /// `originalUnitId`.
    #[serde(rename = "originalUnitId")]
    #[schemars(with = "Option<String>")]
    pub original_unit_id: Option<UnitId>,
}

/// Status code that can be removed from an inventory line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum StatusCode {
    /// Code 2.
    Code2,
}
impl JsonSchema for StatusCode {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "StatusCode".into()
    }
    fn json_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({"type":"integer","enum":[2]})
    }
}
impl TryFrom<u8> for StatusCode {
    type Error = String;
    fn try_from(v: u8) -> Result<Self, Self::Error> {
        if v == 2 {
            Ok(Self::Code2)
        } else {
            Err("status code must be 2".into())
        }
    }
}
impl From<StatusCode> for u8 {
    fn from(_: StatusCode) -> Self {
        2
    }
}

/// `InventoryLinePatch` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(clippy::option_option)]
pub struct InventoryLinePatch {
    /// `measurement`.
    #[serde(
        rename = "measurement",
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub measurement: Option<Option<InventoryLineCreate>>,
    /// `customFields`.
    #[serde(
        rename = "customFields",
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub custom_fields: Option<Option<Vec<OptionMeasurementAssociation>>>,
    /// `formulaTermValues`.
    #[serde(
        rename = "formulaTermValues",
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub formula_term_values: Option<Option<Vec<FormulaTermValue>>>,
    /// `validateInput`.
    #[serde(
        rename = "validateInput",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub validate_input: Option<bool>,
}

/// `InventoryBulkPatch` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InventoryBulkPatch {
    /// `measurementIds`.
    #[serde(rename = "measurementIds")]
    #[schemars(with = "Vec<String>")]
    pub measurement_ids: Vec<InventoryLineId>,
    /// `inventoryLinePatches`.
    #[serde(rename = "inventoryLinePatches")]
    pub inventory_line_patches: Vec<InventoryBulkPatchItem>,
}

/// `InventoryStatusUpdate` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InventoryStatusUpdate {
    /// `source`.
    #[serde(rename = "source")]
    pub source: SelectionSource,
    /// `status`.
    #[serde(rename = "status")]
    pub status: EntityStatus,
    /// `selectionId`.
    #[serde(
        rename = "selectionId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Option<String>")]
    pub selection_id: Option<SelectionId>,
    /// `ids`.
    #[serde(rename = "ids", default, skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<Vec<String>>")]
    pub ids: Option<Vec<InventoryLineId>>,
    /// `reportingPeriodId`.
    #[serde(
        rename = "reportingPeriodId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "Option<String>")]
    pub reporting_period_id: Option<ReportingPeriodId>,
}

/// `InventoryStatusResult` fields defined by the platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct InventoryStatusResult {
    /// `selectionId`.
    #[serde(rename = "selectionId")]
    #[schemars(with = "String")]
    pub selection_id: SelectionId,
    /// `count`.
    #[serde(rename = "count")]
    pub count: i64,
    /// `status`.
    #[serde(rename = "status")]
    pub status: EntityStatus,
}

/// A numeric or textual formula term value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum FormulaTermScalar {
    /// Numeric value.
    Number(f64),
    /// Text value.
    Text(String),
}
/// How inventory lines are selected for a status update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum SelectionSource {
    /// Explicit IDs.
    #[serde(rename = "ids")]
    Ids,
    /// Current selection.
    #[serde(rename = "active_selection")]
    ActiveSelection,
    /// Saved selection.
    #[serde(rename = "saved_selection")]
    SavedSelection,
}
#[allow(clippy::option_option)]
fn present<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}
