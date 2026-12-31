//! For one run of the checks: whether a Mac, a Windows PC and Linux let each other in.

#[test]
fn every_system_has_the_same_fingerprint() {
    assert_eq!(format!("{:016x}", mech_net::fingerprint()), "b890da4d870aeea1");
}
