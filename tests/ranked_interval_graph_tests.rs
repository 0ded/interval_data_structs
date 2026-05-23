#[cfg(test)]
mod tests {
    use std::cmp::Ordering;
    use interval_data_structs::types::ranked_interval_graph::RankedIntervalGraph;
    use interval_data_structs::types::u32Interval::U32Interval;
    use interval_data_structs::types::ranked::Ranked;
    use interval_data_structs::types::interval::Interval;
    use std::fmt::Debug;

    // Simple implementation of Ranked for testing
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
    struct SimpleRank {
        rank: usize,
    }

    impl Ranked for SimpleRank {
        fn get_rank(self) -> usize {
            self.rank
        }

        fn is_between(&self, lower: SimpleRank, upper: SimpleRank) -> bool {
            lower.rank >= self.rank && self.rank >= upper.rank
        }

        fn is_below(&self, other: Self) -> bool {
            self.get_rank() < other.get_rank()
        }
    }

    // derived PartialOrd/PartialEq compare `rank` so no manual impl needed

    // Test payload type
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct TestPayload {
        id: u32,
    }

    // Helper function to create a test graph with multiple nodes and edges
    fn create_test_graph() -> RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> {
        let mut graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> = RankedIntervalGraph::new();

        // Create root node (index 0)
        let root_interval = U32Interval::new(0, 1000).unwrap();
        graph.add_node(root_interval, SimpleRank { rank: 0 }, TestPayload { id: 0 });

        // Create child nodes
        let node1_interval = U32Interval::new(10, 100).unwrap();
        let node1_idx = graph.add_node(node1_interval, SimpleRank { rank: 1 }, TestPayload { id: 1 });

        let node2_interval = U32Interval::new(200, 300).unwrap();
        let node2_idx = graph.add_node(node2_interval, SimpleRank { rank: 1 }, TestPayload { id: 2 });

        let node3_interval = U32Interval::new(400, 500).unwrap();
        let node3_idx = graph.add_node(node3_interval, SimpleRank { rank: 1 }, TestPayload { id: 3 });

        // Add edges with intervals
        // Edge from root (0) to node1: intervals [20, 30]
        graph.add_edge(0, node1_idx, U32Interval::new(20, 30).unwrap());

        // Edge from root (0) to node2: intervals [210, 290]
        graph.add_edge(0, node2_idx, U32Interval::new(210, 290).unwrap());

        // Edge from node1 to node3: intervals [50, 60]
        graph.add_edge(node1_idx, node3_idx, U32Interval::new(50, 60).unwrap());

        graph
    }

    #[test]
    fn test_get_nodes_between_interval_empty_graph() {
        let graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> =
            RankedIntervalGraph::new();
        let search_interval = U32Interval::new(10, 100).unwrap();

        let result = graph.get_nodes_between_interval(search_interval);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_get_nodes_between_interval_single_node() {
        let mut graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> = RankedIntervalGraph::new();
        // ensure root exists at index 0
        let root_interval = U32Interval::new(0, 1000).unwrap();
        graph.add_node(root_interval, SimpleRank { rank: 0 }, TestPayload { id: 0 });
        let node_interval = U32Interval::new(10, 100).unwrap();
        let node_idx = graph.add_node(node_interval, SimpleRank { rank: 0 }, TestPayload { id: 1 });

        // Add edge from root to this node with interval [30, 70]
        graph.add_edge(0, node_idx, U32Interval::new(30, 70).unwrap());

        let search_interval = U32Interval::new(20, 80).unwrap();
        let result = graph.get_nodes_between_interval(search_interval);

        // Should find the node because the edge interval [30, 70] is contained in search [20, 80]
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].payload(), &TestPayload { id: 1 });
    }

    #[test]
    fn test_get_nodes_between_interval_multiple_edges_single_node() {
        let mut graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> = RankedIntervalGraph::new();
        let root_interval = U32Interval::new(0, 1000).unwrap();
        graph.add_node(root_interval, SimpleRank { rank: 0 }, TestPayload { id: 0 });
        let node_interval = U32Interval::new(10, 100).unwrap();
        let node_idx = graph.add_node(node_interval, SimpleRank { rank: 0 }, TestPayload { id: 1 });

        // Add multiple edges from root to same node with different intervals
        graph.add_edge(0, node_idx, U32Interval::new(30, 40).unwrap());
        graph.add_edge(0, node_idx, U32Interval::new(50, 60).unwrap());

        let search_interval = U32Interval::new(25, 65).unwrap();
        let result = graph.get_nodes_between_interval(search_interval);

        // Should find the node once (deduplicated)
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].payload(), &TestPayload { id: 1 });
    }

    #[test]
    fn test_get_nodes_between_interval_multiple_nodes() {
        let graph = create_test_graph();

        // Search interval that contains edges to both node1 and node2
        let search_interval = U32Interval::new(15, 295).unwrap();
        let result = graph.get_nodes_between_interval(search_interval);

        // Should find node1, node2, and node3 (their edge intervals are contained)
        assert_eq!(result.len(), 3);

        // Verify we got the correct nodes (order may vary)
        let ids: Vec<u32> = result.iter().map(|n| n.payload().id).collect();
        assert!(ids.contains(&1));
        assert!(ids.contains(&2));
        assert!(ids.contains(&3));
    }

    #[test]
    fn test_get_nodes_between_interval_partial_overlap_start() {
        let mut graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> = RankedIntervalGraph::new();
        let root_interval = U32Interval::new(0, 1000).unwrap();
        graph.add_node(root_interval, SimpleRank { rank: 0 }, TestPayload { id: 0 });
        let node_interval = U32Interval::new(10, 100).unwrap();
        let node_idx = graph.add_node(node_interval, SimpleRank { rank: 0 }, TestPayload { id: 1 });

        // Add edge with interval [50, 100]
        graph.add_edge(0, node_idx, U32Interval::new(50, 100).unwrap());

        // Search interval [40, 60] contains the start point of the edge
        let search_interval = U32Interval::new(40, 60).unwrap();
        let result = graph.get_nodes_between_interval(search_interval);

        // Should find the node because search contains 50 (interval start)
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].payload(), &TestPayload { id: 1 });
    }

    #[test]
    fn test_get_nodes_between_interval_partial_overlap_end() {
        let mut graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> = RankedIntervalGraph::new();
        let root_interval = U32Interval::new(0, 1000).unwrap();
        graph.add_node(root_interval, SimpleRank { rank: 0 }, TestPayload { id: 0 });
        let node_interval = U32Interval::new(10, 100).unwrap();
        let node_idx = graph.add_node(node_interval, SimpleRank { rank: 0 }, TestPayload { id: 1 });

        // Add edge with interval [50, 100]
        graph.add_edge(0, node_idx, U32Interval::new(50, 100).unwrap());

        // Search interval [80, 110] contains the end point of the edge
        let search_interval = U32Interval::new(80, 110).unwrap();
        let result = graph.get_nodes_between_interval(search_interval);

        // Should find the node because search contains 100 (interval end)
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].payload(), &TestPayload { id: 1 });
    }

    #[test]
    fn test_get_nodes_between_interval_no_overlap() {
        let mut graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> = RankedIntervalGraph::new();
        let node_interval = U32Interval::new(10, 100).unwrap();
        let node_idx = graph.add_node(node_interval, SimpleRank { rank: 0 }, TestPayload { id: 1 });

        // Add edge with interval [50, 100]
        graph.add_edge(0, node_idx, U32Interval::new(50, 100).unwrap());

        // Search interval [10, 40] has no overlap with edge interval
        let search_interval = U32Interval::new(10, 40).unwrap();
        let result = graph.get_nodes_between_interval(search_interval);

        // Should not find any nodes
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_get_nodes_between_interval_boundary_exact_match() {
        let mut graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> = RankedIntervalGraph::new();
        let root_interval = U32Interval::new(0, 1000).unwrap();
        graph.add_node(root_interval, SimpleRank { rank: 0 }, TestPayload { id: 0 });
        let node_interval = U32Interval::new(10, 100).unwrap();
        let node_idx = graph.add_node(node_interval, SimpleRank { rank: 0 }, TestPayload { id: 1 });

        // Add edge with interval [50, 100]
        graph.add_edge(0, node_idx, U32Interval::new(50, 100).unwrap());

        // Search interval exactly matches edge interval
        let search_interval = U32Interval::new(50, 100).unwrap();
        let result = graph.get_nodes_between_interval(search_interval);

        // Should find the node
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].payload(), &TestPayload { id: 1 });
    }

    #[test]
    fn test_get_nodes_between_interval_contains_entire_edge() {
        let mut graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> = RankedIntervalGraph::new();
        let root_interval = U32Interval::new(0, 1000).unwrap();
        graph.add_node(root_interval, SimpleRank { rank: 0 }, TestPayload { id: 0 });
        let node_interval = U32Interval::new(10, 100).unwrap();
        let node_idx = graph.add_node(node_interval, SimpleRank { rank: 0 }, TestPayload { id: 1 });

        // Add edge with interval [50, 100]
        graph.add_edge(0, node_idx, U32Interval::new(50, 100).unwrap());

        // Search interval completely contains edge interval
        let search_interval = U32Interval::new(0, 150).unwrap();
        let result = graph.get_nodes_between_interval(search_interval);

        // Should find the node
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].payload(), &TestPayload { id: 1 });
    }

    #[test]
    fn test_get_nodes_between_interval_deduplication() {
        let graph = create_test_graph();

        // Search interval that overlaps with multiple edges to node3
        let search_interval = U32Interval::new(55, 55).unwrap();
        let result = graph.get_nodes_between_interval(search_interval);

        // Should find node3 from the edge [50, 60]
        // Even though there's only one edge to node3, verify deduplication logic
        let ids: Vec<u32> = result.iter().map(|n| n.payload().id).collect();
        assert!(ids.contains(&3));

        // Count occurrences of id 3
        let count = ids.iter().filter(|&&id| id == 3).count();
        assert_eq!(count, 1, "Node 3 should appear exactly once");
    }

    #[test]
    fn test_get_nodes_between_interval_complex_graph() {
        let graph = create_test_graph();

        // Test 1: Search for edges in range [15, 300]
        let search_interval1 = U32Interval::new(15, 300).unwrap();
        let result1 = graph.get_nodes_between_interval(search_interval1);

        // Should find nodes 1, 2 and 3 (edges [20,30], [210,290], [50,60]) are in range
        assert_eq!(result1.len(), 3);
        let ids1: Vec<u32> = result1.iter().map(|n| n.payload().id).collect();
        assert!(ids1.contains(&1));
        assert!(ids1.contains(&2));
        assert!(ids1.contains(&3));

        // Test 2: Search for edges in range [25, 65]
        let search_interval2 = U32Interval::new(25, 65).unwrap();
        let result2 = graph.get_nodes_between_interval(search_interval2);

        // Should find nodes 1 (edge [20,30]) and 3 (edge [50,60])
        assert_eq!(result2.len(), 2);
        let ids2: Vec<u32> = result2.iter().map(|n| n.payload().id).collect();
        assert!(ids2.contains(&1));
        assert!(ids2.contains(&3));

        // Test 3: Search for edges in range [0, 25]
        let search_interval3 = U32Interval::new(0, 25).unwrap();
        let result3 = graph.get_nodes_between_interval(search_interval3);

        // Should find node 1 (edge [20,30] start at 20 is in range)
        assert_eq!(result3.len(), 1);
        assert_eq!(result3[0].payload().id, 1);
    }

    #[test]
    fn test_get_nodes_between_interval_with_root() {
        // Test that root node is properly handled (it's at index 0)
        let mut graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> = RankedIntervalGraph::new();
        let root_interval = U32Interval::new(0, 1000).unwrap();
        graph.add_node(root_interval, SimpleRank { rank: 0 }, TestPayload { id: 0 });

        let node_interval = U32Interval::new(10, 100).unwrap();
        let node_idx = graph.add_node(node_interval, SimpleRank { rank: 1 }, TestPayload { id: 1 });

        // Edge from root (index 0) to node (index 1) with interval [50, 100]
        graph.add_edge(0, node_idx, U32Interval::new(50, 100).unwrap());

        let search_interval = U32Interval::new(50, 100).unwrap();
        let result = graph.get_nodes_between_interval(search_interval);

        // Should find node 1 (not root, since the search looks for nodes connected by edges)
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].payload().id, 1);
    }

    #[test]
    fn test_get_nodes_between_interval_many_nodes_selective_matching() {
        let mut graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> = RankedIntervalGraph::new();
        let root_interval = U32Interval::new(0, 1000).unwrap();
        graph.add_node(root_interval, SimpleRank { rank: 0 }, TestPayload { id: 0 });

        // Create many nodes with edges
        let mut node_ids = Vec::new();
        for i in 0..10 {
            let interval = U32Interval::new(i * 100, i * 100 + 50).unwrap();
            let idx = graph.add_node(interval, SimpleRank { rank: 1 }, TestPayload { id: i as u32 });
            node_ids.push(idx);

            // Add edge from root with distinct intervals
            graph.add_edge(0, idx, U32Interval::new((i * 100 + 10) as u32, (i * 100 + 40) as u32).unwrap());
        }

        // Search for edges in range [210, 350] should match nodes 2 and 3
        let search_interval = U32Interval::new(210, 350).unwrap();
        let result = graph.get_nodes_between_interval(search_interval);

        // Should find nodes at indices 2 and 3 (edges [210,240] and [310,340])
        assert_eq!(result.len(), 2);
        let ids: Vec<u32> = result.iter().map(|n| n.payload().id).collect();
        assert!(ids.contains(&2));
        assert!(ids.contains(&3));
    }

    #[test]
    fn test_get_nodes_between_interval_all_edges_in_range() {
        let mut graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> = RankedIntervalGraph::new();
        let root_interval = U32Interval::new(0, 1000).unwrap();
        graph.add_node(root_interval, SimpleRank { rank: 0 }, TestPayload { id: 0 });

        // Create 5 nodes each with an edge
        for i in 1..=5 {
            let interval = U32Interval::new(10, 100).unwrap();
            let idx = graph.add_node(interval, SimpleRank { rank: 1 }, TestPayload { id: i as u32 });
            // All edges have intervals in [20, 80]
            graph.add_edge(0, idx, U32Interval::new(20u32 + (i as u32), 80u32 - (i as u32)).unwrap());
        }

        // Search for interval that contains all edge ranges
        let search_interval = U32Interval::new(10, 100).unwrap();
        let result = graph.get_nodes_between_interval(search_interval);

        // Should find all 5 nodes
        assert_eq!(result.len(), 5);
        let ids: Vec<u32> = result.iter().map(|n| n.payload().id).collect();
        for i in 1..=5 {
            assert!(ids.contains(&(i as u32)));
        }
    }

    #[test]
    fn test_get_edges_between_interval_and_rank_single() {
        let mut graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> = RankedIntervalGraph::new();
        // root
        let root_interval = U32Interval::new(0, 1000).unwrap();
        graph.add_node(root_interval, SimpleRank { rank: 0 }, TestPayload { id: 0 });

        // upper and lower nodes
        let upper_interval = U32Interval::new(0, 100).unwrap();
        let upper_idx = graph.add_node(upper_interval, SimpleRank { rank: 1 }, TestPayload { id: 1 });
        let lower_interval = U32Interval::new(0, 100).unwrap();
        let lower_idx = graph.add_node(lower_interval, SimpleRank { rank: 5 }, TestPayload { id: 2 });

        // edge root -> upper with end inside search interval so traversal descends
        graph.add_edge(0, upper_idx, U32Interval::new(0, 100).unwrap());
        // target edge upper -> lower
        graph.add_edge(upper_idx, lower_idx, U32Interval::new(0, 100).unwrap());

        let search_interval = U32Interval::new(5, 15).unwrap();
        let search_rank = SimpleRank { rank: 3 };

        let edges = graph.get_edges_between_interval_and_rank(search_interval, search_rank);
        assert_eq!(edges.len(), 1);
        let e = edges[0];
        assert_eq!(e.get_upper_index(), upper_idx);
        assert_eq!(e.get_lower_index(), lower_idx);
    }

    #[test]
    fn test_get_edges_between_interval_and_rank_multiple() {
        let mut graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> = RankedIntervalGraph::new();
        let root_interval = U32Interval::new(0, 1000).unwrap();
        let r = graph.add_node(root_interval, SimpleRank { rank: 0 }, TestPayload { id: 0 });

        // Build two parallel branches with edges that should match
        let a = graph.add_node(U32Interval::new(0, 100).unwrap(), SimpleRank { rank: 1 },
                               TestPayload { id: 1 });
        let b = graph.add_node(U32Interval::new(50, 150).unwrap(), SimpleRank { rank: 3 },
                               TestPayload { id: 2 });
        let c = graph.add_node(U32Interval::new(0, 200).unwrap(), SimpleRank { rank: 5 },
                               TestPayload { id: 3 });

        let mut edges = vec![];
        edges.push(graph.add_edge(r, a, U32Interval::new(0, 100).unwrap()));
        edges.push(graph.add_edge(r, b, U32Interval::new(100, 150).unwrap()));
        edges.push(graph.add_edge(r, c, U32Interval::new(150, 200).unwrap()));
        edges.push(graph.add_edge(a, b, U32Interval::new(50, 100).unwrap()));
        edges.push(graph.add_edge(a, c, U32Interval::new(0, 50).unwrap()));
        edges.push(graph.add_edge(b, c, U32Interval::new(50, 150).unwrap()));


        let mut search_interval = U32Interval::new(75, 175).unwrap();
        let mut search_rank = SimpleRank { rank: 2 };

        let edges = graph.get_edges_between_interval_and_rank(search_interval, search_rank);
        // two matching edges (a->b and c->d)
        assert_eq!(edges.len(), 3);

        let pairs: Vec<(usize, usize)> = edges.iter().map(|e| (e.get_upper_index(), e.get_lower_index())).collect();
        assert!(pairs.contains(&(a, b)));
        assert!(pairs.contains(&(r, b)));
        assert!(pairs.contains(&(r, c)));

        search_interval = U32Interval::new(70, 80).unwrap();
        search_rank = SimpleRank { rank: 3 };
        let edges = graph.get_edges_between_interval_and_rank(search_interval, search_rank);
        assert_eq!(edges.len(), 1);

        let pairs: Vec<(usize, usize)> = edges.iter().map(|e| (e.get_upper_index(), e.get_lower_index())).collect();
        assert!(pairs.contains(&(a, b)));
    }

    #[test]
    fn test_insert_ranked_interval_none_on_equal_lower_rank() {
        let mut graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> = RankedIntervalGraph::new();
        // root
        let root_interval = U32Interval::new(0, 1000).unwrap();
        graph.add_node(root_interval, SimpleRank { rank: 0 }, TestPayload { id: 0 });

        // upper and lower nodes
        let upper_idx = graph.add_node(U32Interval::new(0, 100).unwrap(), SimpleRank { rank: 1 }, TestPayload { id: 1 });
        let lower_idx = graph.add_node(U32Interval::new(0, 100).unwrap(), SimpleRank { rank: 5 }, TestPayload { id: 2 });

        // connect root -> upper so traversal will reach the upper->lower edge
        graph.add_edge(0, upper_idx, U32Interval::new(0, 100).unwrap()).unwrap();
        // add edge upper -> lower
        let edge_idx = graph.add_edge(upper_idx, lower_idx, U32Interval::new(0, 100).unwrap()).unwrap();

        // attempt to insert with rank equal to lower's rank should return None
        let res = graph.insert_ranked_interval(U32Interval::new(10, 20).unwrap(), SimpleRank { rank: 5 }, TestPayload { id: 99 });
        assert!(res.is_none());

        // verify no new node was inserted and original edge still exists
        assert_eq!(graph.nodes.len(), 3);
        assert!(graph.edges.contains_key(&edge_idx));
    }

    #[test]
    fn test_insert_ranked_interval_splits_edge() {
        let mut graph: RankedIntervalGraph<u32, U32Interval, SimpleRank, TestPayload> = RankedIntervalGraph::new();
        // root
        let root_interval = U32Interval::new(0, 1000).unwrap();
        graph.add_node(root_interval, SimpleRank { rank: 0 }, TestPayload { id: 0 });

        // upper and lower nodes
        let upper_idx = graph.add_node(U32Interval::new(0, 100).unwrap(), SimpleRank { rank: 1 }, TestPayload { id: 1 });
        let lower_idx = graph.add_node(U32Interval::new(0, 100).unwrap(), SimpleRank { rank: 5 }, TestPayload { id: 2 });

        // connect root -> upper so traversal will reach the upper->lower edge
        graph.add_edge(0, upper_idx, U32Interval::new(0, 100).unwrap()).unwrap();
        // add edge upper -> lower
        let edge_idx = graph.add_edge(upper_idx, lower_idx, U32Interval::new(0, 100).unwrap()).unwrap();

        // insert a ranked interval in the middle
        let insert_interval = U32Interval::new(20, 40).unwrap();
        let res = graph.insert_ranked_interval(insert_interval.clone(), SimpleRank { rank: 3 }, TestPayload { id: 99 });
        assert!(res.is_some());
        let new_node_idx = res.unwrap();

        // node count increased
        assert_eq!(graph.nodes.len(), 4);

        // the original edge index should now point to an edge upper -> new_node with interval == insert_interval
        let edge = graph.edges.get(&edge_idx).unwrap();
        assert_eq!(edge.get_upper_index(), upper_idx);
        assert_eq!(edge.get_lower_index(), new_node_idx);
        assert_eq!(edge.get_interval().get_start(), insert_interval.get_start());
        assert_eq!(edge.get_interval().get_end(), insert_interval.get_end());

        // there should be an edge from the new node to the original lower node with the intersection interval
        let mut found_new_to_lower = false;
        for e in graph.edges.values() {
            if e.get_upper_index() == new_node_idx && e.get_lower_index() == lower_idx {
                found_new_to_lower = true;
                assert_eq!(e.get_interval().get_start(), insert_interval.get_start());
                assert_eq!(e.get_interval().get_end(), insert_interval.get_end());
            }
        }
        assert!(found_new_to_lower, "Expected edge from new node to lower node not found");

        // there should also be remainder edge(s) from upper -> lower for parts outside the inserted interval
        let mut found_remainder = false;
        for e in graph.edges.values() {
            if e.get_upper_index() == upper_idx && e.get_lower_index() == lower_idx {
                found_remainder = true;
            }
        }
        assert!(found_remainder, "Expected remainder edge(s) from upper to lower");
    }
}
