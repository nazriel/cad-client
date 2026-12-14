use super::{ModelType, requests};
use reqwest::Method;
#[test]
fn recipe_and_model_type_match_contract() {
    let request = requests::list();
    assert_eq!(request.method, Method::GET);
    assert_eq!(request.path, "/api/uncertainties/v1/uncertainties");
    assert_eq!(
        serde_json::to_value(ModelType::EmissionFactorValue).unwrap(),
        "EMISSION_FACTOR_VALUE"
    );
}
