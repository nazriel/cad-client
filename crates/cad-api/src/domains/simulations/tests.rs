use super::{SimulationInput, requests};
use crate::ids::{ReportingPeriodId, SimulationId};
use reqwest::Method;
use serde_json::json;
use uuid::Uuid;
#[test]
fn simulation_requests_use_current_paths_and_paginate() {
    let id = SimulationId::from(Uuid::nil());
    let input = SimulationInput {
        description: "Plan".into(),
        reporting_period_id: ReportingPeriodId::from(Uuid::nil()),
        start_year: 2025,
        end_year: 2030,
        position: 0,
    };
    assert_eq!(requests::list().method, Method::GET);
    assert_eq!(
        requests::get(id).path,
        format!("/api/simulations/v1/simulations/{id}")
    );
    let update = requests::update(id, &input);
    assert_eq!(update.method, Method::PUT);
    assert_eq!(
        serde_json::to_value(update.body.unwrap()).unwrap()["id"],
        json!(id)
    );
    assert_eq!(requests::delete(id).method, Method::DELETE);
    assert_eq!(
        requests::status(id).path,
        format!("/api/simulations/v1/simulations/{id}/status")
    );
    assert_eq!(
        requests::results(id, 2, 100).query,
        Some(vec![
            ("page".into(), "2".into()),
            ("limit".into(), "100".into())
        ])
    );
    assert_eq!(requests::calculate(id).method, Method::PUT);
}
