// use std::collections::HashMap;
// use std::fmt::Debug;
//
// /// Node in the interval tree with generic payload
// #[derive(Clone, Debug)]
// pub struct IntervalNode<T: Clone + Debug, P: Clone + Debug> {
//     pub id: usize,
//     pub interval: T,
//     pub payload: P,
//     pub parent_id: Option<usize>,
// }
//
// impl<T: Clone + Debug, P: Clone + Debug> IntervalNode<T, P> {
//     pub fn new(id: usize, interval: T, payload: P, parent_id: Option<usize>) -> Self {
//         IntervalNode {
//             id,
//             interval,
//             payload,
//             parent_id,
//         }
//     }
// }
//
// /// Interval tree with hierarchical structure and generic payload support
// pub struct IntervalTree<T: Clone + Debug + Interval<V>, V: Clone + Debug + PartialOrd, P: Clone + Debug> {
//     nodes: HashMap<usize, IntervalNode<T, P>>,
//     children: HashMap<usize, Vec<usize>>,
//     next_id: usize,
// }
//
// impl<T: Clone + Debug + Interval<V>, V: Clone + Debug + PartialOrd, P: Clone + Debug> IntervalTree<T, V, P> {
//     /// Create a new empty interval tree
//     pub fn new() -> Self {
//         IntervalTree {
//             nodes: HashMap::new(),
//             children: HashMap::new(),
//             next_id: 0,
//         }
//     }
//
//     /// Insert an interval with payload into the tree
//     pub fn insert(&mut self, interval: T, payload: P) {
//         let new_id = self.next_id;
//         self.next_id += 1;
//
//         // If tree is empty, insert as root
//         if self.nodes.is_empty() {
//             let node = IntervalNode::new(new_id, interval, payload, None);
//             self.nodes.insert(new_id, node);
//             self.children.insert(new_id, Vec::new());
//             return;
//         }
//
//         // Find all root nodes and try to insert
//         let root_ids: Vec<usize> = self
//             .nodes
//             .iter()
//             .filter(|(_, node)| node.parent_id.is_none())
//             .map(|(id, _)| *id)
//             .collect();
//
//         for root_id in root_ids {
//             if self.try_i
//             nsert_under(interval.clone(), payload.clone(), root_id, new_id) {
//                 return;
//             }
//         }
//
//         // If not inserted under any root, create new root
//         let node = IntervalNode::new(new_id, interval, payload, None);
//         self.nodes.insert(new_id, node);
//         self.children.insert(new_id, Vec::new());
//     }
//
//     /// Attempt to insert interval with payload under a specific parent
//     fn try_insert_under(
//         &mut self,
//         interval: T,
//         payload: P,
//         parent_id: usize,
//         new_id: usize,
//     ) -> bool {
//         let parent_interval = self.nodes[&parent_id].interval.clone();
//
//         // Check if interval is subset of parent
//         if !parent_interval.contains_interval(&interval) {
//             return false;
//         }
//
//         // Get existing children of parent
//         let children_ids: Vec<usize> = self.children[&parent_id].clone();
//
//         let mut remaining = vec![(interval.clone(), payload.clone())];
//
//         // Handle overlaps with existing children
//         for child_id in children_ids {
//             let child_interval = self.nodes[&child_id].interval.clone();
//             let mut new_remaining = Vec::new();
//
//             for (rem_interval, rem_payload) in remaining {
//                 if let Some(overlap) = rem_interval.intersect(&child_interval) {
//                     // Recursively insert overlapping part under child
//                     let overlap_id = self.next_id;
//                     self.next_id += 1;
//                     self.try_insert_under(overlap, rem_payload.clone(), child_id, overlap_id);
//                 }
//
//                 // Collect non-overlapping parts
//                 let non_overlapping = rem_interval.subtract(&child_interval);
//                 for non_overlap in non_overlapping {
//                     new_remaining.push((non_overlap, rem_payload.clone()));
//                 }
//             }
//
//             remaining = new_remaining;
//         }
//
//         // Insert non-overlapping parts as direct children
//         for (rem_interval, rem_payload) in remaining {
//             let node = IntervalNode::new(new_id, rem_interval, rem_payload, Some(parent_id));
//             self.nodes.insert(new_id, node);
//             self.children.entry(parent_id).or_insert_with(Vec::new).push(new_id);
//             self.children.insert(new_id, Vec::new());
//         }
//
//         true
//     }
//
//     /// Get all nodes
//     pub fn nodes(&self) -> &HashMap<usize, IntervalNode<T, P>> {
//         &self.nodes
//     }
//
//     /// Get all children relationships
//     pub fn children(&self) -> &HashMap<usize, Vec<usize>> {
//         &self.children
//     }
//
//     /// Get children of a specific node
//     pub fn get_children(&self, node_id: usize) -> Option<&Vec<usize>> {
//         self.children.get(&node_id)
//     }
//
//     /// Get a node by id
//     pub fn get_node(&self, node_id: usize) -> Option<&IntervalNode<T, P>> {
//         self.nodes.get(&node_id)
//     }
//
//     /// Get mutable reference to a node by id
//     pub fn get_node_mut(&mut self, node_id: usize) -> Option<&mut IntervalNode<T, P>> {
//         self.nodes.get_mut(&node_id)
//     }
//
//     /// Get payload of a node
//     pub fn get_payload(&self, node_id: usize) -> Option<&P> {
//         self.nodes.get(&node_id).map(|node| &node.payload)
//     }
//
//     /// Update payload of a node
//     pub fn update_payload(&mut self, node_id: usize, payload: P) -> Option<P> {
//         self.nodes.get_mut(&node_id).map(|node| {
//             let old = node.payload.clone();
//             node.payload = payload;
//             old
//         })
//     }
//
//     /// Find all nodes containing a point, returning (node_id, payload)
//     pub fn find_containing(&self, point: &V) -> Vec<(usize, &P)> {
//         let mut result = Vec::new();
//         let root_ids: Vec<usize> = self
//             .nodes
//             .iter()
//             .filter(|(_, node)| node.parent_id.is_none())
//             .map(|(id, _)| *id)
//             .collect();
//
//         for root_id in root_ids {
//             self.find_containing_recursive(root_id, point, &mut result);
//         }
//
//         result
//     }
//
//     fn find_containing_recursive(&self, node_id: usize, point: &V, result: &mut Vec<(usize, &P)>) {
//         let node = &self.nodes[&node_id];
//
//         if node.interval.contains(point) {
//             result.push((node_id, &node.payload));
//
//             // Check children
//             if let Some(children_ids) = self.children.get(&node_id) {
//                 for child_id in children_ids {
//                     self.find_containing_recursive(*child_id, point, result);
//                 }
//             }
//         }
//     }
//
//     /// Find all nodes overlapping with an interval, returning (node_id, payload)
//     pub fn find_overlapping(&self, interval: &T) -> Vec<(usize, &P)> {
//         let mut result = Vec::new();
//         let root_ids: Vec<usize> = self
//             .nodes
//             .iter()
//             .filter(|(_, node)| node.parent_id.is_none())
//             .map(|(id, _)| *id)
//             .collect();
//
//         for root_id in root_ids {
//             self.find_overlapping_recursive(root_id, interval, &mut result);
//         }
//
//         result
//     }
//
//     fn find_overlapping_recursive(&self, node_id: usize, interval: &T, result: &mut Vec<(usize, &P)>) {
//         let node = &self.nodes[&node_id];
//
//         if node.interval.intersect(interval).is_some() {
//             result.push((node_id, &node.payload));
//
//             // Check children
//             if let Some(children_ids) = self.children.get(&node_id) {
//                 for child_id in children_ids {
//                     self.find_overlapping_recursive(*child_id, interval, result);
//                 }
//             }
//         }
//     }
//
//     /// Get all leaf nodes with their payloads
//     pub fn get_leaves(&self) -> Vec<(usize, &P)> {
//         self.nodes
//             .iter()
//             .filter(|(id, _)| {
//                 self.children
//                     .get(id)
//                     .map(|children| children.is_empty())
//                     .unwrap_or(true)
//             })
//             .map(|(id, node)| (*id, &node.payload))
//             .collect()
//     }
//
//     /// Get the depth of the tree
//     pub fn max_depth(&self) -> usize {
//         let root_ids: Vec<usize> = self
//             .nodes
//             .iter()
//             .filter(|(_, node)| node.parent_id.is_none())
//             .map(|(id, _)| *id)
//             .collect();
//
//         root_ids
//             .iter()
//             .map(|&root_id| self.depth_recursive(root_id))
//             .max()
//             .unwrap_or(0)
//     }
//
//     fn depth_recursive(&self, node_id: usize) -> usize {
//         if let Some(children_ids) = self.children.get(&node_id) {
//             if children_ids.is_empty() {
//                 return 1;
//             }
//             return 1 + children_ids
//                 .iter()
//                 .map(|&child_id| self.depth_recursive(child_id))
//                 .max()
//                 .unwrap_or(0);
//         }
//         1
//     }
//
//     /// Collect payloads from all nodes containing a point
//     pub fn collect_payloads(&self, point: &V) -> Vec<P> {
//         self.find_containing(point)
//             .into_iter()
//             .map(|(_, payload)| payload.clone())
//             .collect()
//     }
//
//     /// Collect payloads from all nodes overlapping with an interval
//     pub fn collect_overlapping_payloads(&self, interval: &T) -> Vec<P> {
//         self.find_overlapping(interval)
//             .into_iter()
//             .map(|(_, payload)| payload.clone())
//             .collect()
//     }
//
//     /// Apply a function to all node payloads
//     pub fn map_payloads<F>(&mut self, mut f: F)
//     where
//         F: FnMut(&mut P),
//     {
//         for node in self.nodes.values_mut() {
//             f(&mut node.payload);
//         }
//     }
//
//     /// Apply a function to payloads of nodes containing a point
//     pub fn map_containing<F>(&mut self, point: &V, mut f: F)
//     where
//         F: FnMut(&mut P),
//     {
//         let node_ids: Vec<usize> = self
//             .find_containing(point)
//             .into_iter()
//             .map(|(id, _)| id)
//             .collect();
//
//         for node_id in node_ids {
//             if let Some(node) = self.nodes.get_mut(&node_id) {
//                 f(&mut node.payload);
//             }
//         }
//     }
//
//     /// Print tree structure for debugging
//     pub fn print_tree(&self) {
//         let root_ids: Vec<usize> = self
//             .nodes
//             .iter()
//             .filter(|(_, node)| node.parent_id.is_none())
//             .map(|(id, _)| *id)
//             .collect();
//
//         for root_id in root_ids {
//             self.print_node(root_id, 0);
//         }
//     }
//
//     fn print_node(&self, node_id: usize, depth: usize) {
//         let indent = "  ".repeat(depth);
//         let node = &self.nodes[&node_id];
//         println!(
//             "{}Node {}: interval={:?}, payload={:?}",
//             indent, node_id, node.interval, node.payload
//         );
//
//         if let Some(children_ids) = self.children.get(&node_id) {
//             for child_id in children_ids {
//                 self.print_node(*child_id, depth + 1);
//             }
//         }
//     }
// }
//
// impl<T: Clone + Debug + Interval<V>, V: Clone + Debug + PartialOrd, P: Clone + Debug> Default
// for IntervalTree<T, V, P>
// {
//     fn default() -> Self {
//         Self::new()
//     }
// }
//
