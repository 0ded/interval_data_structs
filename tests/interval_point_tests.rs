#[cfg(test)]
mod tests {
    use interval_data_structs::types::interval_point::IntervalPoint;
    use super::*;
    use interval_data_structs::types::ipv4::IPv4;

    #[test]
    fn test_from_ip_string_valid() {
        let ip = IPv4::from_ip_string("192.168.1.1").unwrap();
        assert_eq!(ip.to_string(), "192.168.1.1");
    }

    #[test]
    fn test_from_ip_string_invalid() {
        assert!(IPv4::from_ip_string("256.1.1.1").is_err());
        assert!(IPv4::from_ip_string("invalid").is_err());
        assert!(IPv4::from_ip_string("192.168.1").is_err());
    }

    #[test]
    fn test_to_string() {
        let ip = IPv4::from_ip_string("10.0.0.1").unwrap();
        assert_eq!(ip.to_string(), "10.0.0.1");
    }

    #[test]
    fn test_display() {
        let ip = IPv4::from_ip_string("172.16.0.1").unwrap();
        assert_eq!(format!("{}", ip), "172.16.0.1");
    }

    #[test]
    fn test_next() {
        let ip = IPv4::from_ip_string("192.168.1.1").unwrap();
        let next_ip = ip.next();
        assert_eq!(next_ip.to_string(), "192.168.1.2");
    }

    #[test]
    fn test_next_octet_overflow() {
        let ip = IPv4::from_ip_string("192.168.1.255").unwrap();
        let next_ip = IPv4::next(&ip);
        assert_eq!(next_ip.to_string(), "192.168.2.0");
    }

    #[test]
    fn test_next_max_saturates() {
        let ip = IPv4::from_ip_string("255.255.255.255").unwrap();
        let next_ip = ip.next();
        assert_eq!(next_ip.to_string(), "255.255.255.255");
    }

    #[test]
    fn test_prev() {
        let ip = IPv4::from_ip_string("192.168.1.2").unwrap();
        let prev_ip = ip.prev();
        assert_eq!(prev_ip.to_string(), "192.168.1.1");
    }

    #[test]
    fn test_prev_octet_underflow() {
        let ip = IPv4::from_ip_string("192.168.2.0").unwrap();
        let prev_ip = ip.prev();
        assert_eq!(prev_ip.to_string(), "192.168.1.255");
    }

    #[test]
    fn test_prev_min_saturates() {
        let ip = IPv4::from_ip_string("0.0.0.0").unwrap();
        let prev_ip = ip.prev();
        assert_eq!(prev_ip.to_string(), "0.0.0.0");
    }

    #[test]
    fn test_is_between_inclusive() {
        let start = IPv4::from_ip_string("192.168.1.1").unwrap();
        let end = IPv4::from_ip_string("192.168.1.100").unwrap();
        let mid = IPv4::from_ip_string("192.168.1.50").unwrap();

        assert!(mid.is_between(&start, &end));
    }

    #[test]
    fn test_is_between_boundaries() {
        let start = IPv4::from_ip_string("192.168.1.1").unwrap();
        let end = IPv4::from_ip_string("192.168.1.100").unwrap();

        assert!(start.is_between(&start, &end));
        assert!(end.is_between(&start, &end));
    }

    #[test]
    fn test_is_between_outside_range() {
        let start = IPv4::from_ip_string("192.168.1.1").unwrap();
        let end = IPv4::from_ip_string("192.168.1.100").unwrap();
        let outside_low = IPv4::from_ip_string("192.168.0.255").unwrap();
        let outside_high = IPv4::from_ip_string("192.168.2.1").unwrap();

        assert!(!outside_low.is_between(&start, &end));
        assert!(!outside_high.is_between(&start, &end));
    }

    #[test]
    fn test_equals() {
        let ip1 = IPv4::from_ip_string("192.168.1.1").unwrap();
        let ip2 = IPv4::from_ip_string("192.168.1.1").unwrap();
        let ip3 = IPv4::from_ip_string("192.168.1.2").unwrap();

        assert!(ip1.equals(&ip2));
        assert!(!ip1.equals(&ip3));
    }

    #[test]
    fn test_equality_operator() {
        let ip1 = IPv4::from_ip_string("192.168.1.1").unwrap();
        let ip2 = IPv4::from_ip_string("192.168.1.1").unwrap();
        let ip3 = IPv4::from_ip_string("192.168.1.2").unwrap();

        assert_eq!(ip1, ip2);
        assert_ne!(ip1, ip3);
    }

    #[test]
    fn test_from_ipv4addr() {
        let addr = std::net::Ipv4Addr::new(10, 0, 0, 1).to_bits();
        let ip = IPv4::from_u32(addr);
        assert_eq!(ip.to_string(), "10.0.0.1");
    }

    #[test]
    fn test_clone_and_copy() {
        let ip1 = IPv4::from_ip_string("192.168.1.1").unwrap();
        let ip2 = ip1;
        let ip3 = ip1.clone();

        assert_eq!(ip1, ip2);
        assert_eq!(ip1, ip3);
    }

    #[test]
    fn test_inner() {
        let ip = IPv4::from_ip_string("192.168.1.1").unwrap();
        let addr = ip.inner();
        assert_eq!(addr, std::net::Ipv4Addr::new(192, 168, 1, 1));
    }

    #[test]
    fn test_sequential_next_prev() {
        let ip = IPv4::from_ip_string("192.168.1.100").unwrap();
        let next = ip.next();
        let back = next.prev();

        assert_eq!(ip, back);
    }

    #[test]
    fn test_large_range() {
        let start = IPv4::from_ip_string("0.0.0.0").unwrap();
        let end = IPv4::from_ip_string("255.255.255.255").unwrap();
        let mid = IPv4::from_ip_string("128.0.0.0").unwrap();

        assert!(mid.is_between(&start, &end));
    }
}
