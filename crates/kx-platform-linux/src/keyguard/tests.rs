use super::*;

/// The shipped table, which must parse.
fn shipped() -> &'static Table {
    SHIPPED.as_ref().unwrap()
}

#[test]
fn the_shipped_table_names_one_item_in_the_login_collection() {
    let table = shipped();
    assert_eq!(table.collection, "default");
    assert!(!table.label.is_empty() && !table.aad.is_empty());
    assert!(table.attributes.len() >= 2, "a schema and the app");
    assert!(
        table.wait() > Duration::ZERO && table.wait() < Duration::from_secs(5),
        "a short wait, so start-up never stalls on a hung keyring"
    );
    assert!(table.rest() > table.wait(), "start-up pays one wait");
    assert!(
        table
            .no_service
            .iter()
            .all(|n| n.starts_with("org.freedesktop.DBus.Error."))
    );
}
