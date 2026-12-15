use icentral_operation::Operation;

#[test]
fn operation_predicates_match_both_edits() {
    assert_eq!(Operation::default(), Operation::Insertion);
    assert!(Operation::Insertion.is_insertion());
    assert!(!Operation::Insertion.is_deletion());
    assert!(Operation::Deletion.is_deletion());
    assert!(!Operation::Deletion.is_insertion());
}
