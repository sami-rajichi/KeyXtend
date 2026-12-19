use super::*;

fn table() -> &'static Table {
    TABLE.as_ref().expect("the shipped open table reads")
}

#[test]
fn the_shipped_table_reads() {
    let t = table();
    assert!(t.wait().as_millis() > 0);
    assert!(t.no_portal("org.freedesktop.DBus.Error.ServiceUnknown"));
    assert!(!t.no_portal("org.freedesktop.portal.Error.NotAllowed"));
    assert_ne!(t.codes.lost, t.codes.refused);
}

#[test]
fn network_program_and_removable_disks_are_away_and_local_ones_are_not() {
    let t = table();
    // NFS, CIFS, FUSE, FAT and ISO 9660, as linux/magic.h names them.
    for away in [0x6969, 0xFF53_4D42, 0x6573_5546, 0x4D44, 0x9660] {
        assert!(t.away(away), "{away:#x}");
    }
    // ext4, Btrfs, XFS and tmpfs.
    for local in [0xEF53, 0x9123_683E, 0x5846_5342, 0x0102_1994] {
        assert!(!t.away(local), "{local:#x}");
    }
}

#[test]
fn a_link_is_unavailable_without_a_portal_and_refused_when_it_says_no() {
    let t = table();
    assert_eq!(Sent::Taken.link(t), Ok(()));
    assert_eq!(Sent::NoPortal.link(t), Err(LinkError::Unavailable));
    assert_eq!(Sent::Lost.link(t), Err(LinkError::Unavailable));
    assert_eq!(
        Sent::Refused.link(t),
        Err(LinkError::Refused(t.codes.refused))
    );
}

#[test]
fn a_folder_s_refusal_names_lost_or_refused() {
    let t = table();
    assert_eq!(Sent::Taken.code(t), None);
    assert_eq!(Sent::NoPortal.code(t), Some(t.codes.lost));
    assert_eq!(Sent::Lost.code(t), Some(t.codes.lost));
    assert_eq!(Sent::Refused.code(t), Some(t.codes.refused));
}
