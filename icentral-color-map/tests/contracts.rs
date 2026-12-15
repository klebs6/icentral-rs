use icentral_color_map::{Color, ColorMap};
use icentral_nodeid::NodeId;

#[test]
fn sparse_color_map_keeps_original_node_ids() {
    let a = NodeId::from(41);
    let b = NodeId::from(81);
    let mut colors = ColorMap::new_from_nodes(vec![a, b], "colors");

    assert_eq!(colors.len(), 2);
    assert_eq!(colors.color_for_node(a), Color::None);
    colors.set_color_for_node_grey(b);
    assert!(colors.is_colored(b));
    assert!(!colors.is_colored(a));

    *colors.color_mut(b) = Color::None;
    assert_eq!(colors.color_ref(b), &Color::None);
}

#[test]
fn reinitializing_indexed_colors_clears_previous_marks() {
    let b = NodeId::from(1);
    let c = NodeId::from(2);
    let mut colors = ColorMap::new(2, "colors");
    colors.set_color_for_node_grey(b);

    colors.reinit(3);

    assert_eq!(colors.len(), 3);
    assert!(!colors.is_colored(b));
    assert!(!colors.is_colored(c));
}
