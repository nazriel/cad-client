use super::*;
use serde_json::json;
use uuid::Uuid;
#[test]
fn allocation_update_uses_parent_id_for_every_association() {
    let id = AllocationKeyId::from_uuid(Uuid::from_u128(1));
    let product = ProductId::from_uuid(Uuid::from_u128(2));
    let input = AllocationKeyUpdate {
        label: "Example".into(),
        description: String::new(),
        allocation_key_product_associations: vec![AllocationKeyAssociationInput {
            product_id: product,
            percentage: Some(50.0),
        }],
    };
    let wire = serde_json::to_value(AllocationUpdateWire::new(id, &input)).unwrap();
    assert_eq!(wire["id"], id.to_string());
    assert_eq!(
        wire["allocationKeyProductAssociations"][0]["allocationKeyId"],
        id.to_string()
    );
    assert_eq!(
        wire["allocationKeyProductAssociations"][0]["productId"],
        product.to_string()
    );
}
#[test]
fn patch_preserves_omitted_and_null_fields() {
    let input: InventoryAllocationPatch =
        serde_json::from_value(json!({"allocationKeyId":null})).unwrap();
    assert_eq!(
        serde_json::to_value(input).unwrap(),
        json!({"allocationKeyId":null})
    );
}
#[test]
fn product_response_accepts_server_id() {
    let p:Product=serde_json::from_value(json!({"id":"00000000-0000-0000-0000-000000000001", "label":"A", "description":null,"grossOutput":null,"grossOutputUnitId":null,"price":null,"priceUnitId":null})).unwrap();
    assert_eq!(p.input.label.as_deref(), Some("A"));
}
