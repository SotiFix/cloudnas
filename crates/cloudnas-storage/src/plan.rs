//! Pure layout planning over selected stable identifiers. No device is touched.
//! Selection is order-independent and a plan is only produced from eligible disks.

use std::collections::BTreeSet;
use std::fmt;

use crate::graph::{Inventory, InventoryError, StableId};
use crate::guard::{check_eligible, GuardReport, Ineligible};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// One disk, no redundancy.
    Basic,
    /// Two disks mirrored. Usable capacity equals the smallest member.
    Raid1,
}

impl Layout {
    pub fn member_count(self) -> usize {
        match self {
            Self::Basic => 1,
            Self::Raid1 => 2,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub stable_id: StableId,
    pub name: String,
    pub size_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutPlan {
    pub layout: Layout,
    /// Sorted by stable identifier, so the input order does not matter.
    pub members: Vec<Member>,
    pub usable_bytes: u64,
    /// Capacity on members that the layout cannot use.
    pub unused_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanError {
    WrongMemberCount {
        expected: usize,
        actual: usize,
    },
    DuplicateSelection(StableId),
    Resolve(InventoryError),
    Ineligible {
        stable_id: StableId,
        reason: Ineligible,
    },
    Overflow,
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongMemberCount { expected, actual } => {
                write!(f, "layout needs {expected} disk(s), {actual} selected")
            }
            Self::DuplicateSelection(id) => write!(f, "disk {id} selected twice"),
            Self::Resolve(error) => write!(f, "selection refused: {error}"),
            Self::Ineligible { stable_id, reason } => {
                write!(f, "disk {stable_id} refused: {reason}")
            }
            Self::Overflow => f.write_str("capacity arithmetic overflowed"),
        }
    }
}

impl std::error::Error for PlanError {}

pub fn plan_layout(
    inventory: &Inventory,
    report: &GuardReport,
    layout: Layout,
    selection: &[StableId],
) -> Result<LayoutPlan, PlanError> {
    let expected = layout.member_count();
    if selection.len() != expected {
        return Err(PlanError::WrongMemberCount {
            expected,
            actual: selection.len(),
        });
    }

    let mut seen = BTreeSet::new();
    let mut members = Vec::with_capacity(expected);
    for id in selection {
        if !seen.insert(id) {
            return Err(PlanError::DuplicateSelection(id.clone()));
        }
        let device = inventory.by_stable_id(id).map_err(PlanError::Resolve)?;
        check_eligible(inventory, report, device).map_err(|reason| PlanError::Ineligible {
            stable_id: id.clone(),
            reason,
        })?;
        members.push(Member {
            stable_id: id.clone(),
            name: device.name.clone(),
            size_bytes: device.size_bytes,
        });
    }
    members.sort_by(|a, b| a.stable_id.cmp(&b.stable_id));

    let total = members
        .iter()
        .try_fold(0u64, |sum, member| sum.checked_add(member.size_bytes))
        .ok_or(PlanError::Overflow)?;
    let usable = members.iter().map(|member| member.size_bytes).min().ok_or(
        PlanError::WrongMemberCount {
            expected,
            actual: 0,
        },
    )?;
    let count = u64::try_from(members.len()).map_err(|_| PlanError::Overflow)?;
    let unused = total
        .checked_sub(usable.checked_mul(count).ok_or(PlanError::Overflow)?)
        .ok_or(PlanError::Overflow)?;

    Ok(LayoutPlan {
        layout,
        members,
        usable_bytes: usable,
        unused_bytes: unused,
    })
}
