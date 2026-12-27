//! Synthetic dependency graph; an ordering is a separate, explicitly requested operation.
use std::collections::VecDeque;

#[derive(Debug, PartialEq, Eq)]
enum OrderError {
    UnknownNode,
    Cycle,
}

/// Returns one topological ordering, not a ranking of intrinsic worth.
/// Edges point from dependent to support.
fn dependency_order(n: usize, edges: &[(usize, usize)]) -> Result<Vec<usize>, OrderError> {
    let mut outgoing = vec![Vec::new(); n];
    let mut incoming = vec![0usize; n];
    for &(a, b) in edges {
        if a >= n || b >= n {
            return Err(OrderError::UnknownNode);
        }
        outgoing[a].push(b);
        incoming[b] += 1;
    }
    let mut ready: VecDeque<_> = (0..n).filter(|&i| incoming[i] == 0).collect();
    let mut order = Vec::with_capacity(n);
    while let Some(a) = ready.pop_front() {
        order.push(a);
        for &b in &outgoing[a] {
            incoming[b] -= 1;
            if incoming[b] == 0 {
                ready.push_back(b);
            }
        }
    }
    if order.len() == n { Ok(order) } else { Err(OrderError::Cycle) }
}

fn main() {
    for (name, n, edges) in [
        ("human → oxygen", 2, vec![(0, 1)]),
        ("computer → electricity", 2, vec![(0, 1)]),
        ("reciprocal support", 2, vec![(0, 1), (1, 0)]),
        ("three-node cycle", 3, vec![(0, 1), (1, 2), (2, 0)]),
    ] {
        println!("{name}: {:?}", dependency_order(n, &edges));
    }
    println!("A valid topological order is not a value judgment.");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_way_support() {
        assert_eq!(dependency_order(2, &[(0, 1)]), Ok(vec![0, 1]));
    }
    #[test]
    fn reciprocal_support_is_not_strict_order() {
        assert_eq!(dependency_order(2, &[(0, 1), (1, 0)]), Err(OrderError::Cycle));
    }
    #[test]
    fn longer_cycle() {
        assert_eq!(dependency_order(3, &[(0, 1), (1, 2), (2, 0)]), Err(OrderError::Cycle));
    }
    #[test]
    fn self_loop() {
        assert_eq!(dependency_order(1, &[(0, 0)]), Err(OrderError::Cycle));
    }
    #[test]
    fn dag_respects_edges() {
        let edges = [(0, 2), (1, 2), (2, 3), (0, 2)];
        let order = dependency_order(5, &edges).unwrap();
        for (a, b) in edges {
            assert!(order.iter().position(|&x| x == a).unwrap() <
                    order.iter().position(|&x| x == b).unwrap());
        }
        assert_eq!(order.len(), 5);
    }
    #[test]
    fn invalid_endpoint() {
        assert_eq!(dependency_order(2, &[(0, 2)]), Err(OrderError::UnknownNode));
    }
    #[test]
    fn empty_graph() {
        assert_eq!(dependency_order(0, &[]), Ok(vec![]));
    }
}
