struct GraphHash;
struct PathCounts(String);
struct Edges(String);

impl PathCounts {
    fn new(name: &str) -> Self {
        Self(name.to_owned())
    }
}

impl Edges {
    fn named(name: &str) -> Self {
        Self(name.to_owned())
    }
}

icentral_json::allow_twolevel_named_members!(
    GraphHash [ path_counts ] PathCounts [ new ];
    GraphHash [ edges ] Edges [ named ]
);

#[test]
fn external_macro_preserves_address_kinds_and_escapes_names() {
    let parent = "graph \"revision\"";
    let child = "counts\nnext";
    let counts = GraphHash::path_counts(parent, child);
    let address: serde_json::Value = serde_json::from_str(&counts.0).unwrap();
    assert_eq!(
        address,
        serde_json::json!({
            "parent_address": {"GraphHash": {"name": parent}},
            "child_address": {"PathCounts": {"name": child}}
        })
    );

    let edges = GraphHash::edges(parent, "edges");
    let address: serde_json::Value = serde_json::from_str(&edges.0).unwrap();
    assert_eq!(address["child_address"]["Edges"]["name"], "edges");
}
