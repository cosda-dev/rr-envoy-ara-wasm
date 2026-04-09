use std::collections::{HashMap, VecDeque};

pub fn topo_sort(edges: &[(String, String)]) -> Vec<String> {
    let mut indegree: HashMap<String, usize> = HashMap::new();
    let mut graph: HashMap<String, Vec<String>> = HashMap::new();

    for (from, to) in edges {
        graph.entry(from.clone()).or_default().push(to.clone());
        *indegree.entry(to.clone()).or_insert(0) += 1;
        indegree.entry(from.clone()).or_insert(0);
    }

    let mut queue: VecDeque<String> = indegree
        .iter()
        .filter(|(_, &d)| d == 0)
        .map(|(k, _)| k.clone())
        .collect();

    let mut result = Vec::new();

    while let Some(node) = queue.pop_front() {
        result.push(node.clone());
        if let Some(nexts) = graph.get(&node) {
            for n in nexts {
                if let Some(d) = indegree.get_mut(n) {
                    *d = d.saturating_sub(1);
                    if *d == 0 {
                        queue.push_back(n.clone());
                    }
                }
            }
        }
    }

    result
}
