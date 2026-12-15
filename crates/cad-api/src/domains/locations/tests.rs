use super::lookup_request;
use reqwest::Method;
#[test]
fn lookup_uses_search_term_as_query() {
    let r = lookup_request("Brussels, Belgium");
    assert_eq!(r.method, Method::GET);
    assert_eq!(r.path, "/api/locations/v1/location-details");
    assert_eq!(
        r.query.unwrap(),
        [("searchTerm".into(), "Brussels, Belgium".into())]
    );
    assert!(r.body.is_none());
}
