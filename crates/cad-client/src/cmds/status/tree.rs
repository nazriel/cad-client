//! Resolves status collections into a hierarchy without dropping orphans.
use crate::error::CliError;
use cad_api::{
    domains::statuses::{Status, StatusGroup, StatusSet},
    ids::{StatusGroupId, StatusSetId},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct StatusTree {
    sets: Vec<SetTree>,
    unassigned_groups: Vec<GroupTree>,
    unassigned_statuses: Vec<Status>,
}
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct SetTree {
    #[serde(flatten)]
    set: StatusSet,
    groups: Vec<GroupTree>,
}
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct GroupTree {
    #[serde(flatten)]
    group: StatusGroup,
    statuses: Vec<Status>,
}
impl StatusTree {
    pub(super) fn build(
        mut sets: Vec<StatusSet>,
        mut groups: Vec<StatusGroup>,
        mut statuses: Vec<Status>,
    ) -> Result<Self, CliError> {
        sets.sort_by_key(|s| (s.position, s.id));
        groups.sort_by_key(|g| (g.position, g.id));
        statuses.sort_by_key(|s| (s.position, s.id));
        let mut set_ids = BTreeSet::new();
        let mut group_ids = BTreeSet::new();
        if sets.iter().any(|s| !set_ids.insert(s.id))
            || groups.iter().any(|g| !group_ids.insert(g.id))
        {
            return Err(CliError::Input(
                "status tree cannot resolve duplicate set or group IDs".into(),
            ));
        }
        let mut status_by_group: BTreeMap<StatusGroupId, Vec<Status>> = BTreeMap::new();
        for status in statuses {
            status_by_group
                .entry(status.status_group_id)
                .or_default()
                .push(status);
        }
        let mut group_by_set: BTreeMap<StatusSetId, Vec<GroupTree>> = BTreeMap::new();
        let mut unassigned_groups = Vec::new();
        for group in groups {
            let set_id = group.status_set_id;
            let node = GroupTree {
                statuses: status_by_group.remove(&group.id).unwrap_or_default(),
                group,
            };
            if let Some(id) = set_id.filter(|id| set_ids.contains(id)) {
                group_by_set.entry(id).or_default().push(node);
            } else {
                unassigned_groups.push(node);
            }
        }
        let sets = sets
            .into_iter()
            .map(|set| SetTree {
                groups: group_by_set.remove(&set.id).unwrap_or_default(),
                set,
            })
            .collect();
        let mut unassigned_statuses: Vec<_> = status_by_group.into_values().flatten().collect();
        unassigned_statuses.sort_by_key(|s| (s.position, s.id));
        Ok(Self {
            sets,
            unassigned_groups,
            unassigned_statuses,
        })
    }
}
/// Transform the resolved hierarchy into rows for the terminal table renderer.
pub(crate) fn table_rows(value: &Value) -> Result<Value, CliError> {
    fn add_group(rows: &mut Vec<Value>, group: GroupTree, last: bool) {
        let branch = "+-- ";
        let continuation = if last { "    " } else { "|   " };
        rows.push(json!({"hierarchy":format!("{branch}{}", group.group.name), "OK?":null, "warnings (API value)":group.group.warnings}));
        for status in group.statuses {
            let branch = "+-- ";
            rows.push(json!({"hierarchy":format!("{continuation}{branch}{}", status.name), "description":status.description, "OK?":if status.is_achieved { "ok" } else { "not-ok" }, "warnings (API value)":null}));
        }
    }
    let tree: StatusTree = serde_json::from_value(value.clone())
        .map_err(|e| CliError::Input(format!("could not render status tree: {e}")))?;
    let mut rows = Vec::new();
    for node in tree.sets {
        rows.push(json!({"hierarchy":node.set.name, "OK?":null, "warnings (API value)":node.set.warnings}));
        let count = node.groups.len();
        for (index, group) in node.groups.into_iter().enumerate() {
            add_group(&mut rows, group, index + 1 == count);
        }
    }
    if !tree.unassigned_groups.is_empty() {
        rows.push(
            json!({"hierarchy":"Unassigned groups", "OK?":null, "warnings (API value)":null}),
        );
        let count = tree.unassigned_groups.len();
        for (index, group) in tree.unassigned_groups.into_iter().enumerate() {
            add_group(&mut rows, group, index + 1 == count);
        }
    }
    if !tree.unassigned_statuses.is_empty() {
        rows.push(
            json!({"hierarchy":"Unassigned statuses", "OK?":null, "warnings (API value)":null}),
        );
        for status in tree.unassigned_statuses {
            let branch = "+-- ";
            rows.push(json!({"hierarchy":format!("{branch}{}", status.name), "description":status.description, "OK?":if status.is_achieved { "ok" } else { "not-ok" }, "warnings (API value)":null}));
        }
    }
    Ok(Value::Array(rows))
}
