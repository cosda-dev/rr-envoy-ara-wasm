use crate::hash::hash_bytes;
use crate::types::{Dag, Edge, Node, NodeKind};

pub fn build_from_execution(input: &[u8], output: &[u8], artifacts: &[Vec<u8>]) -> Dag {
    build_from_hasi(input, output, artifacts)
}

pub fn build_from_hasi(input: &[u8], output: &[u8], artifacts: &[Vec<u8>]) -> Dag {
    let input_hash = hash_bytes(input);
    let exec_hash = hash_bytes(output);

    let input_node = Node {
        id: input_hash,
        kind: NodeKind::Input,
        hash: input_hash,
    };
    let exec_node = Node {
        id: exec_hash,
        kind: NodeKind::Execution,
        hash: exec_hash,
    };

    let mut dag = Dag::default();
    dag.add_node(input_node.clone());
    dag.add_node(exec_node.clone());
    dag.add_edge(Edge::new(input_node.id, exec_node.id, "processed_by"));

    for artifact in artifacts {
        let a = hash_bytes(artifact);
        dag.add_node(Node {
            id: a,
            kind: NodeKind::Artifact,
            hash: a,
        });
        dag.add_edge(Edge::new(exec_node.id, a, "produces"));
    }

    dag
}

