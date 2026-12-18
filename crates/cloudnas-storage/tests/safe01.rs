//! SAFE-01 acceptance tests: T-021 (system aliases and partitions), T-022 (oversized
//! system disk) and T-023 (duplicate IDs and reordering). Virtual fixtures only.

use cloudnas_storage::{
    authorize_destructive, check_eligible, plan_layout, Denied, Device, DeviceKind, GuardError,
    GuardReport, Ineligible, Inventory, InventoryError, Layout, PlanError, Protection, StableId,
};

const TB2: u64 = 2_000_000_000_000;
const TB4: u64 = 4_000_000_000_000;

fn id(value: &str) -> StableId {
    StableId::new(value).expect("fixture identifier is valid")
}

/// System disk sda (explicitly eligible, to prove protection overrides eligibility),
/// with ESP, root and OSDATA partitions and an unpartitioned tail.
fn system_devices() -> Vec<Device> {
    vec![
        Device::new("sda", DeviceKind::Disk, TB2)
            .with_stable_id(id("wwn-sys"))
            .explicitly_eligible(),
        Device::new("sda1", DeviceKind::Partition, 512 << 20).with_parent("sda"),
        Device::new("sda2", DeviceKind::Partition, 50 << 30).with_parent("sda"),
        Device::new("sda3", DeviceKind::Partition, 1_900_000_000_000).with_parent("sda"),
    ]
}

fn inventory(extra: Vec<Device>, extra_aliases: &[(&str, &str)]) -> Inventory {
    let mut devices = system_devices();
    devices.extend(extra);
    let mut aliases = vec![
        ("/dev/sda".to_owned(), "sda".to_owned()),
        ("/dev/disk/by-id/ata-sys".to_owned(), "sda".to_owned()),
        ("/dev/sda2".to_owned(), "sda2".to_owned()),
    ];
    aliases.extend(
        extra_aliases
            .iter()
            .map(|(alias, target)| ((*alias).to_owned(), (*target).to_owned())),
    );
    Inventory::new(devices, aliases).expect("fixture inventory is valid")
}

fn eligible_disk(name: &str, wwn: &str, size: u64) -> Device {
    Device::new(name, DeviceKind::Disk, size)
        .with_stable_id(id(wwn))
        .explicitly_eligible()
}

/// Standard fixture: system disk plus three eligible disks, one with a USB alias.
fn fixture() -> Inventory {
    inventory(
        vec![
            eligible_disk("sdb", "wwn-b", TB4),
            eligible_disk("sdc", "wwn-c", TB4),
            eligible_disk("sdd", "wwn-d", TB2),
        ],
        &[("/dev/disk/by-id/usb-b", "sdb")],
    )
}

fn report_for(inventory: &Inventory) -> GuardReport {
    GuardReport::evaluate(inventory, &["/dev/sda2"]).expect("system root resolves")
}

fn verdict(extra: Vec<Device>, name: &str) -> Result<(), Ineligible> {
    let inv = inventory(extra, &[]);
    let report = report_for(&inv);
    let device = inv.device(name).expect("fixture device exists");
    check_eligible(&inv, &report, device)
}

// ---------- T-021: system device aliases and partitions ----------

#[test]
fn t021_system_disk_partitions_and_aliases_are_all_protected() {
    let inv = fixture();
    let report = report_for(&inv);

    assert_eq!(report.protection("sda2"), Some(Protection::SystemRoot));
    assert_eq!(report.protection("sda"), Some(Protection::SystemDisk));
    assert_eq!(report.protection("sda1"), Some(Protection::SystemDependent));
    assert_eq!(report.protection("sda3"), Some(Protection::SystemDependent));
    assert_eq!(report.protection("sdb"), None);

    for target in [
        "/dev/sda",
        "sda",
        "/dev/disk/by-id/ata-sys",
        "/dev/sda2",
        "sda3",
    ] {
        assert!(
            matches!(
                authorize_destructive(&inv, &report, target),
                Err(Denied::Ineligible(Ineligible::Protected(_)))
            ),
            "{target} must be denied"
        );
    }
    assert!(authorize_destructive(&inv, &report, "/dev/disk/by-id/usb-b").is_ok());
}

#[test]
fn t021_system_disk_is_refused_by_layout_planning() {
    let inv = fixture();
    let report = report_for(&inv);

    let basic = plan_layout(&inv, &report, Layout::Basic, &[id("wwn-sys")]);
    assert!(matches!(
        basic,
        Err(PlanError::Ineligible {
            reason: Ineligible::Protected(Protection::SystemDisk),
            ..
        })
    ));
}

#[test]
fn t021_guard_reserves_whole_disk_when_only_a_partition_is_named() {
    let inv = fixture();
    let report = GuardReport::evaluate(&inv, &["sda1"]).expect("partition resolves");
    assert_eq!(report.protection("sda"), Some(Protection::SystemDisk));
    assert_eq!(report.protection("sda2"), Some(Protection::SystemDependent));
    assert_eq!(report.protection("sda1"), Some(Protection::SystemRoot));
}

#[test]
fn t021_guard_fails_closed_without_or_with_unknown_system_devices() {
    let inv = fixture();
    assert_eq!(
        GuardReport::evaluate(&inv, &[]),
        Err(GuardError::NoSystemRoots)
    );
    assert!(matches!(
        GuardReport::evaluate(&inv, &["/dev/nope"]),
        Err(GuardError::Inventory(InventoryError::NotFound(_)))
    ));
}

// ---------- T-022: oversized system disk ----------

#[test]
fn t022_oversized_system_disk_offers_no_capacity_even_when_explicitly_eligible() {
    let inv = fixture();
    let report = report_for(&inv);
    let system = inv.device("sda").expect("system disk exists");

    assert!(system.explicitly_eligible);
    assert_eq!(
        check_eligible(&inv, &report, system),
        Err(Ineligible::Protected(Protection::SystemDisk))
    );
    for partition in ["sda1", "sda2", "sda3"] {
        let device = inv.device(partition).expect("partition exists");
        assert!(
            check_eligible(&inv, &report, device).is_err(),
            "{partition}"
        );
    }
}

#[test]
fn t022_oversized_system_disk_cannot_be_paired_into_a_mirror() {
    let inv = fixture();
    let report = report_for(&inv);

    let mirror = plan_layout(&inv, &report, Layout::Raid1, &[id("wwn-sys"), id("wwn-b")]);
    assert!(matches!(mirror, Err(PlanError::Ineligible { .. })));
}

// ---------- T-023: duplicate IDs and reordering ----------

#[test]
fn t023_duplicate_stable_id_is_ambiguous_and_never_selected() {
    let inv = inventory(
        vec![
            eligible_disk("sdb", "wwn-b", TB4),
            eligible_disk("sdc", "wwn-c", TB4),
            eligible_disk("sde", "wwn-b", TB4),
        ],
        &[],
    );
    let report = report_for(&inv);

    assert!(matches!(
        inv.by_stable_id(&id("wwn-b")),
        Err(InventoryError::Ambiguous(_))
    ));
    assert!(matches!(
        plan_layout(&inv, &report, Layout::Raid1, &[id("wwn-b"), id("wwn-c")]),
        Err(PlanError::Resolve(InventoryError::Ambiguous(_)))
    ));
    assert!(matches!(
        authorize_destructive(&inv, &report, "sdb"),
        Err(Denied::Ineligible(Ineligible::Ambiguous))
    ));
    assert!(matches!(
        authorize_destructive(&inv, &report, "sde"),
        Err(Denied::Ineligible(Ineligible::Ambiguous))
    ));
    assert!(plan_layout(&inv, &report, Layout::Basic, &[id("wwn-c")]).is_ok());
}

#[test]
fn t023_system_disk_duplicate_id_cannot_redirect_an_action_to_another_disk() {
    let inv = inventory(vec![eligible_disk("sde", "wwn-sys", TB4)], &[]);
    let report = report_for(&inv);

    assert!(matches!(
        plan_layout(&inv, &report, Layout::Basic, &[id("wwn-sys")]),
        Err(PlanError::Resolve(InventoryError::Ambiguous(_)))
    ));
    assert!(matches!(
        authorize_destructive(&inv, &report, "sde"),
        Err(Denied::Ineligible(Ineligible::Ambiguous))
    ));
    assert!(matches!(
        authorize_destructive(&inv, &report, "sda"),
        Err(Denied::Ineligible(Ineligible::Protected(_)))
    ));
}

#[test]
fn t023_selection_order_does_not_change_the_plan() {
    let inv = fixture();
    let report = report_for(&inv);

    let forward = plan_layout(&inv, &report, Layout::Raid1, &[id("wwn-b"), id("wwn-c")])
        .expect("eligible mirror");
    let reversed = plan_layout(&inv, &report, Layout::Raid1, &[id("wwn-c"), id("wwn-b")])
        .expect("eligible mirror");

    assert_eq!(forward, reversed);
    assert_eq!(forward.members[0].stable_id, id("wwn-b"));
    assert_eq!(forward.members[1].stable_id, id("wwn-c"));
}

#[test]
fn t023_duplicate_selection_and_wrong_count_are_refused() {
    let inv = fixture();
    let report = report_for(&inv);

    assert!(matches!(
        plan_layout(&inv, &report, Layout::Raid1, &[id("wwn-b"), id("wwn-b")]),
        Err(PlanError::DuplicateSelection(_))
    ));
    assert_eq!(
        plan_layout(&inv, &report, Layout::Raid1, &[id("wwn-b")]),
        Err(PlanError::WrongMemberCount {
            expected: 2,
            actual: 1
        })
    );
}

// ---------- Eligibility and layout capacity ----------

#[test]
fn eligibility_refuses_each_unsafe_state() {
    let mounted = eligible_disk("sdx", "wwn-x", TB4).mounted();
    assert_eq!(verdict(vec![mounted], "sdx"), Err(Ineligible::Mounted));

    let with_partition = vec![
        eligible_disk("sdx", "wwn-x", TB4),
        Device::new("sdx1", DeviceKind::Partition, 1 << 30).with_parent("sdx"),
    ];
    assert_eq!(
        verdict(with_partition, "sdx"),
        Err(Ineligible::HasDependents)
    );

    let signed = eligible_disk("sdx", "wwn-x", TB4).with_signature();
    assert_eq!(verdict(vec![signed], "sdx"), Err(Ineligible::HasSignature));

    let not_explicit = Device::new("sdx", DeviceKind::Disk, TB4).with_stable_id(id("wwn-x"));
    assert_eq!(
        verdict(vec![not_explicit], "sdx"),
        Err(Ineligible::NotExplicitlyEligible)
    );

    let partial = eligible_disk("sdx", "wwn-x", TB4).probe_incomplete();
    assert_eq!(
        verdict(vec![partial], "sdx"),
        Err(Ineligible::ProbeIncomplete)
    );

    let empty = eligible_disk("sdx", "wwn-x", 0);
    assert_eq!(verdict(vec![empty], "sdx"), Err(Ineligible::Empty));

    let partition = Device::new("sdx1", DeviceKind::Partition, TB4)
        .with_stable_id(id("wwn-p"))
        .explicitly_eligible();
    assert_eq!(verdict(vec![partition], "sdx1"), Err(Ineligible::NotDisk));

    let no_id = Device::new("sdx", DeviceKind::Disk, TB4).explicitly_eligible();
    assert_eq!(verdict(vec![no_id], "sdx"), Err(Ineligible::NoStableId));

    assert_eq!(
        verdict(vec![eligible_disk("sdx", "wwn-x", TB4)], "sdx"),
        Ok(())
    );
}

#[test]
fn basic_plan_uses_the_whole_disk() {
    let inv = fixture();
    let report = report_for(&inv);
    let plan = plan_layout(&inv, &report, Layout::Basic, &[id("wwn-c")]).expect("eligible");

    assert_eq!(plan.members.len(), 1);
    assert_eq!(plan.usable_bytes, TB4);
    assert_eq!(plan.unused_bytes, 0);
}

#[test]
fn mirror_of_unequal_disks_uses_the_smallest_member() {
    let inv = fixture();
    let report = report_for(&inv);
    let plan = plan_layout(&inv, &report, Layout::Raid1, &[id("wwn-b"), id("wwn-d")])
        .expect("eligible mirror");

    assert_eq!(plan.usable_bytes, TB2);
    assert_eq!(plan.unused_bytes, TB2);
}

#[test]
fn mounted_disk_is_refused_for_a_mirror() {
    let inv = inventory(
        vec![
            eligible_disk("sdb", "wwn-b", TB4),
            eligible_disk("sdc", "wwn-c", TB4).mounted(),
        ],
        &[],
    );
    let report = report_for(&inv);
    assert!(matches!(
        plan_layout(&inv, &report, Layout::Raid1, &[id("wwn-b"), id("wwn-c")]),
        Err(PlanError::Ineligible {
            reason: Ineligible::Mounted,
            ..
        })
    ));
}

// ---------- Inventory validation (fail closed) ----------

#[test]
fn inventory_rejects_invalid_graphs() {
    let disk = || Device::new("sdb", DeviceKind::Disk, TB4);

    assert!(matches!(
        Inventory::new(vec![disk(), disk()], vec![]),
        Err(InventoryError::DuplicateName(_))
    ));
    assert!(matches!(
        Inventory::new(
            vec![Device::new("x1", DeviceKind::Partition, 1).with_parent("nope")],
            vec![]
        ),
        Err(InventoryError::UnknownParent { .. })
    ));
    assert!(matches!(
        Inventory::new(vec![disk()], vec![("/dev/x".into(), "nope".into())]),
        Err(InventoryError::UnknownAliasTarget { .. })
    ));
    assert!(matches!(
        Inventory::new(
            vec![disk(), Device::new("sdc", DeviceKind::Disk, TB4)],
            vec![
                ("/dev/x".into(), "sdb".into()),
                ("/dev/x".into(), "sdc".into())
            ]
        ),
        Err(InventoryError::AliasConflict(_))
    ));
    assert!(matches!(
        Inventory::new(
            vec![disk(), Device::new("sdc", DeviceKind::Disk, TB4)],
            vec![("sdc".into(), "sdb".into())]
        ),
        Err(InventoryError::AliasShadowsDevice(_))
    ));
    assert!(matches!(
        Inventory::new(
            vec![
                Device::new("a", DeviceKind::Virtual, 1).with_parent("b"),
                Device::new("b", DeviceKind::Virtual, 1).with_parent("a"),
            ],
            vec![]
        ),
        Err(InventoryError::Cycle(_))
    ));
}

#[test]
fn stable_identifiers_must_be_plain_printable_tokens() {
    assert!(StableId::new("").is_err());
    assert!(StableId::new("has space").is_err());
    assert!(StableId::new("wwn-0x5000c500a1b2c3d4").is_ok());
}

#[test]
fn unknown_paths_and_ids_are_not_found() {
    let inv = fixture();
    let report = report_for(&inv);

    assert!(matches!(
        inv.resolve("/dev/nope"),
        Err(InventoryError::NotFound(_))
    ));
    assert!(matches!(
        plan_layout(&inv, &report, Layout::Basic, &[id("wwn-missing")]),
        Err(PlanError::Resolve(InventoryError::NotFound(_)))
    ));
}
