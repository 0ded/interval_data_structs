#[cfg(test)]
mod tests {
    use interval_data_structs::types::interval::{Interval};
    use interval_data_structs::types::u32Interval::U32Interval;
    use interval_data_structs::types::u128Interval::U128Interval;
    // ============ U32Interval Tests ============

    #[test]
    fn test_u32_interval_new_valid() {
        let interval = U32Interval::new(10, 100).unwrap();
        assert_eq!(interval.get_start(), 10);
        assert_eq!(interval.get_end(), 100);
    }

    #[test]
    fn test_u32_interval_new_equal() {
        let interval = U32Interval::new(50, 50).unwrap();
        assert_eq!(interval.get_start(), 50);
        assert_eq!(interval.get_end(), 50);
    }

    #[test]
    fn test_u32_interval_new_invalid() {
        assert!(U32Interval::new(100, 10).is_none());
    }

    #[test]
    fn test_u32_contains_value_inside() {
        let interval = U32Interval::new(10, 100).unwrap();
        assert!(interval.contains(&50));
    }

    #[test]
    fn test_u32_contains_value_at_boundaries() {
        let interval = U32Interval::new(10, 100).unwrap();
        assert!(interval.contains(&10));
        assert!(interval.contains(&100));
    }

    #[test]
    fn test_u32_contains_value_outside() {
        let interval = U32Interval::new(10, 100).unwrap();
        assert!(!interval.contains(&5));
        assert!(!interval.contains(&105));
    }

    #[test]
    fn test_u32_contains_interval_fully_inside() {
        let interval1 = U32Interval::new(10, 100).unwrap();
        let interval2 = U32Interval::new(30, 70).unwrap();
        assert!(interval1.contains_interval(&interval2));
    }

    #[test]
    fn test_u32_contains_interval_same() {
        let interval1 = U32Interval::new(10, 100).unwrap();
        let interval2 = U32Interval::new(10, 100).unwrap();
        assert!(interval1.contains_interval(&interval2));
    }

    #[test]
    fn test_u32_contains_interval_overlapping() {
        let interval1 = U32Interval::new(10, 100).unwrap();
        let interval2 = U32Interval::new(50, 150).unwrap();
        assert!(!interval1.contains_interval(&interval2));
    }

    #[test]
    fn test_u32_contains_interval_outside() {
        let interval1 = U32Interval::new(10, 100).unwrap();
        let interval2 = U32Interval::new(150, 200).unwrap();
        assert!(!interval1.contains_interval(&interval2));
    }

    #[test]
    fn test_u32_split_around_inside() {
        let interval = U32Interval::new(10, 100).unwrap();
        let other = U32Interval::new(40, 60).unwrap();
        let result = interval.split_around(&other);

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].get_start(), 10);
        assert_eq!(result[0].get_end(), 39);
        assert_eq!(result[1].get_start(), 61);
        assert_eq!(result[1].get_end(), 100);
    }

    #[test]
    fn test_u32_split_around_at_start() {
        let interval = U32Interval::new(10, 100).unwrap();
        let other = U32Interval::new(10, 50).unwrap();
        let result = interval.split_around(&other);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].get_start(), 51);
        assert_eq!(result[0].get_end(), 100);
    }

    #[test]
    fn test_u32_split_around_at_end() {
        let interval = U32Interval::new(10, 100).unwrap();
        let other = U32Interval::new(50, 100).unwrap();
        let result = interval.split_around(&other);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].get_start(), 10);
        assert_eq!(result[0].get_end(), 49);
    }

    #[test]
    fn test_u32_split_around_no_overlap() {
        let interval = U32Interval::new(10, 100).unwrap();
        let other = U32Interval::new(150, 200).unwrap();
        let result = interval.split_around(&other);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].get_start(), 10);
        assert_eq!(result[0].get_end(), 100);
    }

    #[test]
    fn test_u32_union_overlapping() {
        let interval1 = U32Interval::new(10, 100).unwrap();
        let interval2 = U32Interval::new(50, 150).unwrap();
        let result = interval1.union(&interval2).unwrap();

        assert_eq!(result.get_start(), 10);
        assert_eq!(result.get_end(), 150);
    }

    #[test]
    fn test_u32_union_adjacent() {
        let interval1 = U32Interval::new(10, 50).unwrap();
        let interval2 = U32Interval::new(50, 100).unwrap();
        let result = interval1.union(&interval2).unwrap();

        assert_eq!(result.get_start(), 10);
        assert_eq!(result.get_end(), 100);
    }

    #[test]
    fn test_u32_union_contained() {
        let interval1 = U32Interval::new(10, 100).unwrap();
        let interval2 = U32Interval::new(30, 70).unwrap();
        let result = interval1.union(&interval2).unwrap();

        assert_eq!(result.get_start(), 10);
        assert_eq!(result.get_end(), 100);
    }

    #[test]
    fn test_u32_union_disjoint() {
        let interval1 = U32Interval::new(10, 50).unwrap();
        let interval2 = U32Interval::new(60, 100).unwrap();
        assert!(interval1.union(&interval2).is_none());
    }

    #[test]
    fn test_u32_intersect_overlapping() {
        let interval1 = U32Interval::new(10, 100).unwrap();
        let interval2 = U32Interval::new(50, 150).unwrap();
        let result = interval1.intersect(&interval2).unwrap();

        assert_eq!(result.get_start(), 50);
        assert_eq!(result.get_end(), 100);
    }

    #[test]
    fn test_u32_intersect_contained() {
        let interval1 = U32Interval::new(10, 100).unwrap();
        let interval2 = U32Interval::new(30, 70).unwrap();
        let result = interval1.intersect(&interval2).unwrap();

        assert_eq!(result.get_start(), 30);
        assert_eq!(result.get_end(), 70);
    }

    #[test]
    fn test_u32_intersect_same() {
        let interval1 = U32Interval::new(10, 100).unwrap();
        let interval2 = U32Interval::new(10, 100).unwrap();
        let result = interval1.intersect(&interval2).unwrap();

        assert_eq!(result.get_start(), 10);
        assert_eq!(result.get_end(), 100);
    }

    #[test]
    fn test_u32_intersect_disjoint() {
        let interval1 = U32Interval::new(10, 50).unwrap();
        let interval2 = U32Interval::new(60, 100).unwrap();
        assert!(interval1.intersect(&interval2).is_none());
    }

    #[test]
    fn test_u32_intersect_all() {
        let interval = U32Interval::new(20, 80).unwrap();
        let others = vec![
            U32Interval::new(10, 50).unwrap(),
            U32Interval::new(40, 90).unwrap(),
            U32Interval::new(100, 200).unwrap(),
        ];

        let result = interval.intersect_all(&others);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].get_start(), 20);
        assert_eq!(result[0].get_end(), 50);
        assert_eq!(result[1].get_start(), 40);
        assert_eq!(result[1].get_end(), 80);
    }

    #[test]
    fn test_u32_subtract_inside() {
        let interval = U32Interval::new(10, 100).unwrap();
        let other = U32Interval::new(40, 60).unwrap();
        let result = interval.subtract(&other);

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].get_start(), 10);
        assert_eq!(result[0].get_end(), 39);
        assert_eq!(result[1].get_start(), 61);
        assert_eq!(result[1].get_end(), 100);
    }

    #[test]
    fn test_u32_subtract_overlapping_left() {
        let interval = U32Interval::new(10, 100).unwrap();
        let other = U32Interval::new(50, 150).unwrap();
        let result = interval.subtract(&other);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].get_start(), 10);
        assert_eq!(result[0].get_end(), 49);
    }

    #[test]
    fn test_u32_subtract_overlapping_right() {
        let interval = U32Interval::new(50, 150).unwrap();
        let other = U32Interval::new(10, 100).unwrap();
        let result = interval.subtract(&other);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].get_start(), 101);
        assert_eq!(result[0].get_end(), 150);
    }

    #[test]
    fn test_u32_subtract_disjoint() {
        let interval = U32Interval::new(10, 50).unwrap();
        let other = U32Interval::new(60, 100).unwrap();
        let result = interval.subtract(&other);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].get_start(), 10);
        assert_eq!(result[0].get_end(), 50);
    }

    #[test]
    fn test_u32_subtract_from_all() {
        let interval = U32Interval::new(40, 60).unwrap();
        let others = vec![
            U32Interval::new(10, 100).unwrap(),
            U32Interval::new(50, 150).unwrap(),
        ];

        let result = interval.subtract_from_all(&others);
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_u32_inverse() {
        let interval = U32Interval::new(10, 100).unwrap();
        let inverse = interval.inverse();

        assert_eq!(inverse.as_slice()[0].get_start(), 0);
        assert_eq!(inverse.as_slice()[1].get_end(), u32::MAX);
    }

    #[test]
    fn test_u32_get_start() {
        let interval = U32Interval::new(10, 100).unwrap();
        let start = interval.get_start();

        assert_eq!(start, 10);
    }

    #[test]
    fn test_u32_get_end() {
        let interval = U32Interval::new(10, 100).unwrap();
        let end = interval.get_end();

        assert_eq!(end, 100);
    }

    // ============ U128Interval Tests ============

    #[test]
    fn test_u128_interval_new_valid() {
        let interval = U128Interval::new(10, 100).unwrap();
        assert_eq!(interval.get_start(), 10);
        assert_eq!(interval.get_end(), 100);
    }

    #[test]
    fn test_u128_interval_new_invalid() {
        assert!(U128Interval::new(100, 10).is_none());
    }

    #[test]
    fn test_u128_contains_value_inside() {
        let interval = U128Interval::new(10, 100).unwrap();
        assert!(interval.contains(&50));
    }

    #[test]
    fn test_u128_contains_value_outside() {
        let interval = U128Interval::new(10, 100).unwrap();
        assert!(!interval.contains(&105));
    }

    #[test]
    fn test_u128_contains_interval() {
        let interval1 = U128Interval::new(10, 100).unwrap();
        let interval2 = U128Interval::new(30, 70).unwrap();
        assert!(interval1.contains_interval(&interval2));
    }

    #[test]
    fn test_u128_union_overlapping() {
        let interval1 = U128Interval::new(10, 100).unwrap();
        let interval2 = U128Interval::new(50, 150).unwrap();
        let result = interval1.union(&interval2).unwrap();

        assert_eq!(result.get_start(), 10);
        assert_eq!(result.get_end(), 150);
    }

    #[test]
    fn test_u128_intersect_overlapping() {
        let interval1 = U128Interval::new(10, 100).unwrap();
        let interval2 = U128Interval::new(50, 150).unwrap();
        let result = interval1.intersect(&interval2).unwrap();

        assert_eq!(result.get_start(), 50);
        assert_eq!(result.get_end(), 100);
    }

    #[test]
    fn test_u128_intersect_disjoint() {
        let interval1 = U128Interval::new(10, 50).unwrap();
        let interval2 = U128Interval::new(60, 100).unwrap();
        assert!(interval1.intersect(&interval2).is_none());
    }

    #[test]
    fn test_u128_subtract_inside() {
        let interval = U128Interval::new(10, 100).unwrap();
        let other = U128Interval::new(40, 60).unwrap();
        let result = interval.subtract(&other);

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].get_start(), 10);
        assert_eq!(result[0].get_end(), 39);
        assert_eq!(result[1].get_start(), 61);
        assert_eq!(result[1].get_end(), 100);
    }

    #[test]
    fn test_u128_intersect_all() {
        let interval = U128Interval::new(20, 80).unwrap();
        let others = vec![
            U128Interval::new(10, 50).unwrap(),
            U128Interval::new(40, 90).unwrap(),
        ];

        let result = interval.intersect_all(&others);
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_u128_inverse() {
        let interval = U128Interval::new(10, 100).unwrap();
        let inverse = interval.inverse();

        assert_eq!(inverse.as_slice()[0].get_start(), 0);
        assert_eq!(inverse.as_slice()[1].get_end(), u128::MAX);
    }

    #[test]
    fn test_u128_get_start() {
        let interval = U128Interval::new(10, 100).unwrap();
        let start = interval.get_start();

        assert_eq!(start, 10);
    }

    #[test]
    fn test_u128_get_end() {
        let interval = U128Interval::new(10, 100).unwrap();
        let end = interval.get_end();

        assert_eq!(end, 100);
    }

    #[test]
    fn test_u128_large_values() {
        let interval = U128Interval::new(u128::MAX - 100, u128::MAX).unwrap();
        assert!(interval.contains(&(u128::MAX - 50)));
        assert!(!interval.contains(&(u128::MAX - 101)));
    }
}
