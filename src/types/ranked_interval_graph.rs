use std::collections::{HashMap, HashSet};
use crate::types::interval::Interval;
// use crate::types::interval_point::IntervalPoint;
use crate::types::ranked::Ranked;
use crate::types::ranked_interval_node::RankedIntervalNode;
use crate::types::domain::Domain;

pub type NodeIndex = usize;
pub type EdgeIndex = usize;


pub struct RankedIntervalGraphEdge<D: Domain, I: Interval<D>, R> where R: Ranked {
    upper_index: NodeIndex,
    lower_index: NodeIndex,
    interval: I,
    upper_rank: R,
    lower_rank: R,
    phantom: std::marker::PhantomData<D>,
}

impl<D: Domain, I: Interval<D>, R: Ranked> RankedIntervalGraphEdge<D, I, R> {
    pub fn new(upper_index: NodeIndex, lower_index: NodeIndex,
           interval: I,
            upper_rank: R, lower_rank: R) -> Option<Self> {
        // require upper_index to be less than lower_index (e.g., root 0 -> child 1)
        if upper_index >= lower_index {
            return None;
        }

        Some(RankedIntervalGraphEdge {
            upper_index, lower_index, interval, upper_rank, lower_rank,
            phantom: std::marker::PhantomData,
        })
    }

    pub fn get_interval(&self) -> &I {
        &self.interval
    }

    pub fn get_lower_index(&self) -> NodeIndex {
        self.lower_index
    }

    pub fn get_upper_index(&self) -> NodeIndex {
        self.upper_index
    }

    pub fn get_lower_rank(&self) -> &R {
        &self.lower_rank
    }

    pub fn get_upper_rank(&self) -> &R {
        &self.upper_rank
    }

    pub fn is_crossing_ranked_interval(&self, interval: I, rank: R)
        -> (Option<I>) {
        let _intersection = self.interval.intersect(&interval);
        if rank.is_between(self.upper_rank, self.lower_rank) &&
            (_intersection.is_some()) {
            return _intersection;
        }
        None
    }
}

pub struct RankedIntervalGraph<D: Domain, I: Interval<D>, R: Ranked, P> {
    pub root: NodeIndex,
    pub nodes: HashMap<NodeIndex, RankedIntervalNode<D, I, R, P>>,
    pub edges: HashMap<EdgeIndex, RankedIntervalGraphEdge<D, I, R>>,
    pub lower_to_upper_map: HashMap<NodeIndex, Vec<EdgeIndex>>,
    pub upper_to_lower_map: HashMap<NodeIndex, Vec<EdgeIndex>>,
    pub next_index: NodeIndex,
}

impl<D: Domain, I: Interval<D> + Clone, R: Ranked, P: Clone> RankedIntervalGraph<D, I, R, P> {
    pub fn new() -> RankedIntervalGraph<D, I, R, P> {
        RankedIntervalGraph {
            root: 0,
            nodes: HashMap::new(),
            edges: HashMap::new(),
            lower_to_upper_map: HashMap::new(),
            upper_to_lower_map: HashMap::new(),
            next_index: 1,
        }
    }

    pub fn get_edges(&self, edge_indexes: Vec<EdgeIndex>) -> Vec<&RankedIntervalGraphEdge<D, I, R>> {
        let mut edges: Vec<&RankedIntervalGraphEdge<D, I, R>> = Vec::new();

        for edge_index in edge_indexes {
            match self.edges.get(&edge_index) {
                Some(edge) => {
                    edges.push(edge);
                }
                None => {}
            }
        }
        edges
    }

    pub fn get_nodes(&self, node_indexes: Vec<NodeIndex>) -> Vec<&RankedIntervalNode<D, I, R, P>> {
        let mut nodes: Vec<&RankedIntervalNode<D, I, R, P>> = Vec::new();

        for nodes_index in node_indexes {
            match self.nodes.get(&nodes_index) {
                Some(node) => {
                    nodes.push(node);
                }
                None => {}
            }
        }
        nodes
    }

    pub fn get_nodes_between_interval(&self, interval: I)
        -> Vec<&RankedIntervalNode<D, I, R, P>> {
        let mut nodes_hash = HashSet::new();
        let mut nodes: Vec<&RankedIntervalNode<D, I, R, P>> = Vec::new();
        let interval_clone = interval.clone();
        let interval_start = interval.get_start();
        let interval_end = interval_clone.get_end();
        for (_, edge) in &self.edges {
            let edge_interval = edge.get_interval().clone();
            let edge_start = edge_interval.clone().get_start();
            let edge_end = edge_interval.get_end();
            // check interval overlap: not (edge_end < interval_start || edge_start > interval_end)
            if !(edge_end < interval_start || edge_start > interval_end) {
                if let Some(node) = self.nodes.get(&edge.lower_index) {
                    let is_unique = nodes_hash.insert(edge.lower_index);
                    if is_unique {
                        nodes.push(node);
                    }
                }
            }
        }
        nodes
    }

    pub fn get_edges_from_node(&self, node_index: NodeIndex) -> Vec<EdgeIndex> {
        let mut edges = self.upper_to_lower_map.get(&node_index);
        if let Some(edges) = edges {
            edges.clone()
        }
        else {
            vec![]
        }
    }

    pub fn get_edges_between_interval_and_rank(&self, interval: I, rank: R) ->
                                                                  Vec<&RankedIntervalGraphEdge<D, I, R>> {
        let mut edges: Vec<&RankedIntervalGraphEdge<D, I, R>> = Vec::new();

        let mut _edges = self.get_edges_from_node(self.root);

        while _edges.clone().len() > 0 {
            let mut __edges = vec![];
            println!("_edges: {:?}", _edges);
            for edge_index in _edges.clone() {
                println!("{}", edge_index);
                if let Some(edge) = self.edges.get(&edge_index) {
                    if Self::is_relevant_edge(interval.clone(), rank, edge) {
                        println!("Relevant edge: {}", edge_index);
                        edges.push(edge);
                    } else if interval.intersect(&edge.interval).is_some() {
                        println!("Relevant edge below: {}", edge_index);
                        __edges.extend(self.get_edges_from_node(edge.lower_index));
                        println!("__edges: {:?}", __edges);

                    }

                }
            }
            _edges = __edges;
        }

        edges
    }

    pub fn get_edge_indexes_between_interval_and_rank(&self, interval: I, rank: R) -> Vec<EdgeIndex> {
        let mut edges: Vec<EdgeIndex> = Vec::new();

        let mut _edges = self.get_edges_from_node(self.root);

        while _edges.clone().len() > 0 {
            let mut __edges = vec![];
            println!("_edges: {:?}", _edges);
            for edge_index in _edges.clone() {
                println!("{}", edge_index);
                if let Some(edge) = self.edges.get(&edge_index) {
                    if Self::is_relevant_edge(interval.clone(), rank, edge) {
                        println!("Relevant edge: {}", edge_index);
                        edges.push(edge_index);
                    } else if interval.intersect(&edge.interval).is_some() {
                        println!("Relevant edge below: {}", edge_index);
                        __edges.extend(self.get_edges_from_node(edge.lower_index));
                        println!("__edges: {:?}", __edges);

                    }

                }
            }
            _edges = __edges;
        }

        edges
    }

    fn is_relevant_edge(interval: I, rank: R, edge: &RankedIntervalGraphEdge<D, I, R>) -> bool {
        interval.intersect(&edge.interval).is_some() &&
            rank.is_between(edge.lower_rank.clone(), edge.upper_rank.clone())
    }

    pub fn insert_ranked_interval(&mut self, interval: I, rank: R, payload: P) -> Option<NodeIndex> {

        let edge_indexes = self.get_edge_indexes_between_interval_and_rank(interval.clone(), rank);

        // quick validate: if any matching edge has the same lower_rank as the insert rank, abort
        for edge_index in &edge_indexes {
            if let Some(edge) = self.edges.get(edge_index) {
                if edge.lower_rank == rank {
                    return None;
                }
            }
        }

        let node_idx = self.add_node(interval.clone(), rank, payload);

        // now take ownership of each matching edge so we can mutate the maps safely
        for idx in edge_indexes {
            if let Some(edge) = self.edges.remove(&idx) {
                let remainders = edge.interval.subtract(&interval);
                if let Some(intersection) = edge.interval.intersect(&interval) {
                    let new_upper_edge =
                        RankedIntervalGraphEdge::new(edge.upper_index, node_idx, interval.clone(),
                                                     edge.upper_rank, rank);
                    match new_upper_edge {
                        Some(new_upper_edge) => {
                            // insert the new upper edge at the original index
                            self.edges.insert(idx, new_upper_edge);
                            // add edge from new node down to the old lower node for the intersection
                            self.add_edge(node_idx, edge.lower_index, intersection.clone());
                            // add remainder edges from the original upper to the original lower
                            for remainder in remainders {
                                self.add_edge(edge.upper_index, edge.lower_index, remainder);
                            }
                        }
                        None => {
                            return None;
                        }
                    }
                } else {
                    // if there's no intersection we should restore the removed edge
                    self.edges.insert(idx, edge);
                }
            }
        }
        Some(node_idx)
    }

    pub fn add_node(&mut self, interval: I, rank: R, payload: P) -> NodeIndex {
        if self.nodes.is_empty() {
            // first node inserted becomes the root at index 0
            self.nodes.insert(0, RankedIntervalNode::new(interval, rank, payload));
            0
        } else {
            let index = self.next_index;
            self.next_index += 1;
            self.nodes.insert(index, RankedIntervalNode::new(interval, rank, payload));
            index
        }
    }

    pub fn add_edge(&mut self, upper_index: NodeIndex, lower_index: NodeIndex,
                    interval: I) -> Option<EdgeIndex> {
        if self.nodes.contains_key(&upper_index) && self.nodes.contains_key(&lower_index) {
            let Some(upper_node) = self.nodes.get(&upper_index) else {
                return None;
            };
            let Some(lower_node) = self.nodes.get(&lower_index) else {
                return None;
            };
            if let Some(edge) =
                RankedIntervalGraphEdge::new(upper_index, lower_index,
                                             interval,
                                             upper_node.rank(), lower_node.rank()) {
                let edge_index = self.next_index;
                self.next_index += 1;
                self.edges.insert(edge_index, edge);

                self.lower_to_upper_map.entry(lower_index).or_insert_with(Vec::new).push(edge_index);
                self.upper_to_lower_map.entry(upper_index).or_insert_with(Vec::new).push(edge_index);

                Some(edge_index)
            }
            else {
                None
            }
        }
        else {
            None
        }
    }

    fn  get_node_indexes_between_interval_under_node(&self, interval: I, node_index: NodeIndex)
        -> Option<Vec<NodeIndex>> {
        let mut nodes = Vec::new();

        if let Some(_root) = self.nodes.get(&node_index) {
            let children_indexes = self.upper_to_lower_map.get(&node_index);
            match children_indexes {
                Some(children_indexes) => {
                    for edge in self.get_edges(children_indexes.clone()) {
                        let e = edge.get_interval().clone();
                        if interval.contains(&e.clone().get_start()) ||
                            interval.contains(&e.get_end()) {
                            nodes.push(edge.lower_index);
                        }
                    }
                    nodes.push(self.root);
                    Some(nodes)
                },
                None => None
            }
        } else {
            None
        }
    }

    // remove a single node and reconnect incoming edges to outgoing edges
    fn remove_node(&mut self, node_index: NodeIndex) -> Option<NodeIndex> {
        if !self.nodes.contains_key(&node_index) {
            return None;
        }

        // collect incoming edges (edges that point to this node as lower)
        let incoming_edges = self.lower_to_upper_map.remove(&node_index).unwrap_or_default();
        // collect outgoing edges (edges that originate from this node as upper)
        let outgoing_edges = self.upper_to_lower_map.remove(&node_index).unwrap_or_default();

        // Hold parsed edge data for reconnection
        let mut uppers: Vec<(NodeIndex, I)> = Vec::new();
        let mut lowers: Vec<(NodeIndex, I)> = Vec::new();

        // remove incoming edges from global edge map and record their upper_index and interval
        for eidx in incoming_edges.iter() {
            if let Some(edge) = self.edges.remove(eidx) {
                // remove this edge index from the upper_to_lower_map of the upper node
                if let Some(vec) = self.upper_to_lower_map.get_mut(&edge.upper_index) {
                    vec.retain(|x| x != eidx);
                }
                uppers.push((edge.upper_index, edge.interval));
            }
        }

        // remove outgoing edges from global edge map and record their lower_index and interval
        for eidx in outgoing_edges.iter() {
            if let Some(edge) = self.edges.remove(eidx) {
                // remove this edge index from the lower_to_upper_map of the lower node
                if let Some(vec) = self.lower_to_upper_map.get_mut(&edge.lower_index) {
                    vec.retain(|x| x != eidx);
                }
                lowers.push((edge.lower_index, edge.interval));
            }
        }

        // create bypass edges between each upper and each lower for any intersecting interval
        for (up_idx, up_interval) in uppers.iter() {
            for (low_idx, low_interval) in lowers.iter() {
                if let Some(intersection) = up_interval.intersect(&low_interval) {
                    // add_edge will validate nodes exist and use their ranks
                    let _ = self.add_edge(*up_idx, *low_idx, intersection);
                }
            }
        }

        // finally remove the node itself
        self.nodes.remove(&node_index);

        Some(node_index)
    }

    // remove nodes that intersect `interval` and have the provided `rank`.
    pub fn remove_ranked_interval(&mut self, interval: I, rank: R) -> Option<Vec<NodeIndex>> {
        let mut to_remove: Vec<NodeIndex> = Vec::new();
        for (idx, node) in &self.nodes {
            if node.rank() == rank && node.interval().intersect(&interval).is_some() {
                to_remove.push(*idx);
            }
        }

        if to_remove.is_empty() {
            return None;
        }

        let mut removed: Vec<NodeIndex> = Vec::new();
        for idx in to_remove {
            if let Some(n) = self.remove_node(idx) {
                removed.push(n);
            }
        }

        Some(removed)
    }

    // remove all nodes with the provided rank anywhere in the graph
    pub fn remove_rank(&mut self, rank: R) -> Option<Vec<NodeIndex>> {
        let mut to_remove: Vec<NodeIndex> = Vec::new();
        for (idx, node) in &self.nodes {
            if node.rank() == rank {
                to_remove.push(*idx);
            }
        }

        if to_remove.is_empty() {
            return None;
        }

        let mut removed: Vec<NodeIndex> = Vec::new();
        for idx in to_remove {
            if let Some(n) = self.remove_node(idx) {
                removed.push(n);
            }
        }
        Some(removed)
    }
}