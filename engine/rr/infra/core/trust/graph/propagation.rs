use super::TrustGraph;

pub fn propagate(graph: &TrustGraph, actor_id: &str) -> f32 {
    let mut score = 0.0;

    for edge in &graph.edges {
        if edge.to == actor_id {
            if let Some(source) = graph.nodes.get(&edge.from) {
                score += source.reputation_score * edge.trust_value;
            }
        }
    }

    score
}
