// ---------------- [ File: icentral-qube/src/qube.rs ]
crate::ix!();

//-------------------------------------------[icentral/src/qube.cc]

/**
  | returns true is muc and cycle share a
  | vertex
  |
  */
pub fn shared_vertex_with_muc_and_cycle<GH>(
    muc:   &MinimumUnionCycle<GH>,
    cycle: &Cycle

) -> Result<bool,BetweennessCentralityError> 
where GH: GraphHashMucInterface
{
    Ok(cycle.edges().iter().any(|edge| {
        muc.has_map_for_node(edge.src) || muc.has_map_for_node(edge.dst)
    }))
}

pub fn shared_vertex(
    c1: &Cycle,
    c2: &Cycle

) -> bool {
    let (smaller, larger) = if c1.num_edges() <= c2.num_edges() {
        (c1.edges(), c2.edges())
    } else {
        (c2.edges(), c1.edges())
    };

    let (Some(first_small), Some(first_large)) = (smaller.first(), larger.first()) else {
        return false;
    };
    if shares_endpoint(first_small, first_large) {
        return true;
    }

    // Small cycles benefit from scanning without allocation. Hash larger
    // cycles after the first-pair check so an immediate match stays cheap.
    if smaller.len() <= 32 {
        for left in smaller {
            for right in larger {
                if shares_endpoint(left, right) {
                    return true;
                }
            }
        }
        return false;
    }

    let mut vertices = HashSet::with_capacity(smaller.len());
    for edge in smaller {
        vertices.insert(edge.src);
        vertices.insert(edge.dst);
    }
    larger.iter().any(|edge| vertices.contains(&edge.src) || vertices.contains(&edge.dst))
}

fn shares_endpoint(left: &Edge, right: &Edge) -> bool {
    left.src == right.src || left.src == right.dst || left.dst == right.src || left.dst == right.dst
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cycle(vertices: &[usize]) -> Cycle {
        let edges = vertices.iter().zip(vertices.iter().cycle().skip(1))
            .map(|(&from, &to)| Edge::new_with_ids(from, to))
            .collect();
        Cycle::from_edges(edges)
    }

    #[test]
    fn cycle_intersection_is_symmetric_across_both_lookup_paths() {
        let small = cycle(&[0, 1, 2]);
        let large = cycle(&(100..170).collect::<Vec<_>>());
        let shares_small = cycle(&[2, 3, 4]);
        let shares_large = cycle(&(169..240).collect::<Vec<_>>());
        let disjoint_large = cycle(&(240..310).collect::<Vec<_>>());
        let empty = cycle(&[]);

        for (left, right, expected) in [
            (&small, &shares_small, true),
            (&small, &large, false),
            (&large, &large, true),
            (&large, &shares_large, true),
            (&large, &disjoint_large, false),
            (&empty, &large, false),
        ] {
            assert_eq!(shared_vertex(left, right), expected);
            assert_eq!(shared_vertex(right, left), expected);
        }
    }
}
