//! CN-008/009: synthetic utility responses only. Never open any device.
use cloudnas_hardware::{ProbeError, Reading};
use cloudnas_probes::command::{CommandOutput, ProbeCommand, Runner};
use cloudnas_probes::{addresses, smart_health, SmartHealth, SmartTarget};

struct Fixture<'a> {
    expected: ProbeCommand,
    status: u8,
    body: &'a str,
}

impl Runner for Fixture<'_> {
    fn run(&self, command: ProbeCommand) -> Reading<CommandOutput> {
        assert_eq!(command, self.expected);
        Ok(CommandOutput {
            status: self.status,
            stdout: self.body.as_bytes().to_vec(),
        })
    }
}

fn ip(body: &str) -> Fixture<'_> {
    Fixture {
        expected: ProbeCommand::Addresses,
        status: 0,
        body,
    }
}

#[test]
fn returns_both_families_and_an_unconfigured_interface() -> Reading<()> {
    let links = addresses(&ip(r#"[
        {"ifname":"enp0s1","ifindex":2,"addr_info":[
            {"family":"inet","local":"192.0.2.1","prefixlen":24,"scope":"global"},
            {"family":"inet6","local":"2001:db8::1","prefixlen":64}
        ]},
        {"ifname":"bond0.5","ifindex":8,"addr_info":[]}
    ]"#))?;
    assert_eq!(links.len(), 2);
    let entries = &links[0].addresses;
    assert_eq!(entries[0].address.to_string(), "192.0.2.1");
    assert_eq!(entries[0].prefix, 24);
    assert_eq!(entries[1].address.to_string(), "2001:db8::1");
    assert_eq!(entries[1].prefix, 64);
    assert_eq!(links[1].name, "bond0.5");
    assert!(links[1].addresses.is_empty());
    Ok(())
}

#[test]
fn rejects_incomplete_or_ambiguous_interface_snapshots() {
    assert_eq!(addresses(&ip("[]")), Err(ProbeError::Missing));
    for body in [
        "[",
        r#"[{"ifname":"eth0","ifindex":1}]"#,
        r#"[{"ifname":"bad\u001b","ifindex":1,"addr_info":[]}]"#,
        r#"[{"ifname":"eth0","ifindex":1,"addr_info":[]},{"ifname":"eth1","ifindex":1,"addr_info":[]}]"#,
        r#"[{"ifname":"eth0","ifindex":1,"addr_info":[]},{"ifname":"eth0","ifindex":2,"addr_info":[]}]"#,
    ] {
        assert_eq!(addresses(&ip(body)), Err(ProbeError::InvalidData));
    }
    assert_eq!(
        addresses(&Fixture {
            status: 1,
            ..ip("[]")
        }),
        Err(ProbeError::CommandFailed)
    );
}

#[test]
fn rejects_invalid_ip_or_prefix() {
    for addr in [
        r#"{"family":"inet","local":"::1","prefixlen":1}"#,
        r#"{"family":"inet","local":"192.0.2.1","prefixlen":33}"#,
        r#"{"family":"inet6","local":"::1","prefixlen":129}"#,
        r#"{"family":"inet","local":"not-an-address","prefixlen":0}"#,
    ] {
        let json = format!(r#"[{{"ifname":"lo","ifindex":1,"addr_info":[{addr}]}}]"#);
        assert_eq!(addresses(&ip(&json)), Err(ProbeError::InvalidData));
    }
}

#[test]
fn smart_rejects_paths_partitions_and_options() {
    for name in [
        "",
        "-a",
        "/dev/sda",
        "../sda",
        "sd",
        "sda1",
        "sda\n",
        "sda;id",
        "nvme0",
        "nvme0n0",
        "nvme0n1p1",
        "nvme+1n1",
        "nvme1n01",
        "loop0",
        "dm-1",
    ] {
        assert_eq!(SmartTarget::new(name), Err(ProbeError::InvalidData));
    }
    for name in ["sdaa", "nvme0n1", "nvme10n23"] {
        assert_eq!(
            SmartTarget::new(name).map(|t| t.name().to_owned()),
            Ok(name.to_owned())
        );
    }
}

fn health(status: u8, body: &str) -> Reading<SmartHealth> {
    let target = SmartTarget::new("sdb")?;
    let fixture = Fixture {
        expected: ProbeCommand::SmartHealth(target.clone()),
        status,
        body,
    };
    smart_health(&fixture, target)
}

const PASS: &str = r#"{"smartctl":{"exit_status":0},"smart_status":{"passed":true}}"#;

#[test]
fn smart_distinguishes_health_failure_from_warnings_and_command_failure() {
    assert_eq!(health(0, PASS), Ok(SmartHealth::Passed));
    assert_eq!(
        health(
            8,
            r#"{"smartctl":{"exit_status":8},"smart_status":{"passed":false}}"#
        ),
        Ok(SmartHealth::Failed)
    );
    assert_eq!(
        health(
            64,
            r#"{"smartctl":{"exit_status":64},"smart_status":{"passed":true}}"#
        ),
        Ok(SmartHealth::Warning(64))
    );
    for status in [1, 2, 4, 12, 255] {
        assert_eq!(health(status, PASS), Err(ProbeError::CommandFailed));
    }
}

#[test]
fn smart_never_accepts_missing_or_contradictory_evidence() {
    assert_eq!(health(8, PASS), Err(ProbeError::InvalidData));
    for body in [
        "",
        r#"{"smartctl":{"exit_status":0}}"#,
        r#"{"smartctl":{"exit_status":0},"smart_status":{"passed":false}}"#,
        r#"{"smartctl":{"exit_status":0},"smart_status":{"passed":true,"passed":false}}"#,
    ] {
        assert_eq!(health(0, body), Err(ProbeError::InvalidData));
    }
}
